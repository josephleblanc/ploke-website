mod site;
mod ui;

#[cfg(target_arch = "wasm32")]
use std::cell::Cell;
use std::{cell::RefCell, env, io, rc::Rc, time::Duration};

use ratatui::Terminal;
use ratatui::{layout::Rect, Frame};
use ratzilla::{
    backend::webgl2::{SelectionMode, WebGl2Backend, WebGl2BackendOptions},
    WebRenderer,
};
use site::SurfaceId;
use ui::contracts::Prototype;
#[cfg(target_arch = "wasm32")]
use ui::input::WheelEvent;
use ui::input::{ElementId, InputEvent, InputRouter, InputTarget, InteractiveRegion};
use ui::prototypes::prototype_by_name;
use ui::snapshot::{parse_frame_list, parse_u16_arg};
#[cfg(target_arch = "wasm32")]
use web_sys::{
    wasm_bindgen::{prelude::Closure, JsCast, JsValue},
    AddEventListenerOptions, MouseEvent as WebMouseEvent, WheelEvent as WebWheelEvent,
};

fn main() -> io::Result<()> {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    let runtime_kind = resolve_runtime_kind(&raw_args)?;
    let args = strip_prototype_args(&raw_args);
    #[cfg(target_arch = "wasm32")]
    let multi_surface_site = matches!(runtime_kind, RuntimeKind::Site(_));
    let runtime = Rc::new(RefCell::new(Runtime::new(runtime_kind)));

    if handle_snapshot_cli(&mut runtime.borrow_mut(), &args)? {
        return Ok(());
    }

    #[cfg(target_arch = "wasm32")]
    if multi_surface_site {
        return run_multi_surface_site();
    }

    let backend = WebGl2Backend::new_with_options(webgl_options(None))?;
    let terminal = Terminal::new(backend)?;
    let input_router = Rc::new(InputRouter::new());

    let key_router = Rc::clone(&input_router);
    let event_state = Rc::clone(&runtime);
    terminal.on_key_event(move |key_event| {
        key_router.handle_input(&mut *event_state.borrow_mut(), InputEvent::Key(key_event));
    });

    let mouse_router = Rc::clone(&input_router);
    let mouse_state = Rc::clone(&runtime);
    terminal.on_mouse_event(move |mouse_event| {
        mouse_router.handle_input(
            &mut *mouse_state.borrow_mut(),
            InputEvent::Mouse(mouse_event),
        );
    });

    #[cfg(target_arch = "wasm32")]
    register_wheel_events(Rc::clone(&input_router), Rc::clone(&runtime))?;

    let viewport_state = Rc::clone(&input_router);
    let render_state = Rc::clone(&runtime);
    #[cfg(target_arch = "wasm32")]
    let started_at_ms = ratzilla::web_sys::window()
        .and_then(|window| window.performance())
        .map(|perf| perf.now())
        .unwrap_or(0.0);
    #[cfg(not(target_arch = "wasm32"))]
    let started_at = std::time::Instant::now();

    terminal.draw_web(move |frame| {
        viewport_state.set_viewport(frame.area());
        #[cfg(target_arch = "wasm32")]
        let elapsed = {
            let now_ms = ratzilla::web_sys::window()
                .and_then(|window| window.performance())
                .map(|perf| perf.now())
                .unwrap_or(started_at_ms);
            Duration::from_secs_f64(((now_ms - started_at_ms).max(0.0)) / 1000.0)
        };
        #[cfg(not(target_arch = "wasm32"))]
        let elapsed = started_at.elapsed();

        render_state.borrow_mut().render(frame, elapsed);
    });

    Ok(())
}

fn webgl_options(grid_id: Option<&str>) -> WebGl2BackendOptions {
    let options = WebGl2BackendOptions::new()
        .enable_hyperlinks()
        .enable_mouse_selection_with_mode(SelectionMode::Linear);

    #[cfg(target_arch = "wasm32")]
    let options = if current_browser_perf() {
        options.measure_performance(true)
    } else {
        options
    };

    if let Some(grid_id) = grid_id {
        options.grid_id(grid_id)
    } else {
        options
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn initialize_router_viewport_once(router: &InputRouter, viewport: Rect) {
    let current = router.viewport();
    if current.width == 0 || current.height == 0 {
        router.set_viewport(viewport);
    }
}

#[cfg(target_arch = "wasm32")]
fn current_browser_perf() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let location = window.location();
    let search = location.search().ok().unwrap_or_default();
    let hash = location.hash().ok().unwrap_or_default();
    parse_search_param(&search, "perf").is_some() || hash.contains("perf")
}

#[cfg(target_arch = "wasm32")]
fn current_browser_hero_preset() -> Option<String> {
    let window = web_sys::window()?;
    let location = window.location();
    let search = location.search().ok().unwrap_or_default();
    let hash = location.hash().ok().unwrap_or_default();
    parse_search_param(&search, "hero").or_else(|| parse_hash_param(&hash, "hero"))
}

#[cfg(target_arch = "wasm32")]
fn current_browser_demo_step() -> Option<usize> {
    let window = web_sys::window()?;
    let location = window.location();
    let search = location.search().ok().unwrap_or_default();
    let hash = location.hash().ok().unwrap_or_default();
    parse_search_param(&search, "demo_step")
        .or_else(|| parse_hash_param(&hash, "demo_step"))
        .and_then(|value| value.parse::<usize>().ok())
}

#[cfg(target_arch = "wasm32")]
fn current_browser_demo_line() -> Option<u16> {
    let window = web_sys::window()?;
    let location = window.location();
    let search = location.search().ok().unwrap_or_default();
    let hash = location.hash().ok().unwrap_or_default();
    parse_search_param(&search, "demo_line")
        .or_else(|| parse_hash_param(&hash, "demo_line"))
        .and_then(|value| value.parse::<u16>().ok())
}

#[cfg(target_arch = "wasm32")]
fn run_multi_surface_site() -> io::Result<()> {
    let hero_preset = current_browser_hero_preset();
    let demo_step = current_browser_demo_step();
    let demo_line = current_browser_demo_line();
    let site = Rc::new(RefCell::new(site::SiteApp::with_startup_state(
        hero_preset.as_deref(),
        demo_step,
        demo_line,
    )));
    let header_router = Rc::new(InputRouter::new());
    let body_router = Rc::new(InputRouter::new());
    let footer_router = Rc::new(InputRouter::new());
    let surface_epoch = Rc::new(Cell::new(1_u32));
    let mut lifecycle = MultiSurfaceLifecycle::default();

    lifecycle.register_persistent_listeners();
    register_multi_surface_key_events(Rc::clone(&body_router), Rc::clone(&site))?;
    register_surface_mouse_events(
        SurfaceId::Header,
        Rc::clone(&header_router),
        Rc::clone(&site),
    )?;
    register_surface_mouse_events(SurfaceId::Body, Rc::clone(&body_router), Rc::clone(&site))?;
    register_surface_mouse_events(
        SurfaceId::Footer,
        Rc::clone(&footer_router),
        Rc::clone(&site),
    )?;
    register_surface_wheel_events(
        SurfaceId::Header,
        Rc::clone(&header_router),
        Rc::clone(&site),
    )?;
    register_surface_wheel_events(SurfaceId::Body, Rc::clone(&body_router), Rc::clone(&site))?;
    register_surface_wheel_events(
        SurfaceId::Footer,
        Rc::clone(&footer_router),
        Rc::clone(&site),
    )?;

    let started_at_ms = ratzilla::web_sys::window()
        .and_then(|window| window.performance())
        .map(|perf| perf.now())
        .unwrap_or(0.0);

    start_multi_surface_terminals(
        &mut lifecycle,
        Rc::clone(&surface_epoch),
        Rc::clone(&header_router),
        Rc::clone(&body_router),
        Rc::clone(&footer_router),
        Rc::clone(&site),
        started_at_ms,
    )?;
    register_surface_rebuild_on_resize(
        Rc::new(RefCell::new(lifecycle)),
        surface_epoch,
        header_router,
        body_router,
        footer_router,
        site,
        started_at_ms,
    )?;

    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn start_multi_surface_terminals(
    lifecycle: &mut MultiSurfaceLifecycle,
    surface_epoch: Rc<Cell<u32>>,
    header_router: Rc<InputRouter>,
    body_router: Rc<InputRouter>,
    footer_router: Rc<InputRouter>,
    site: Rc<RefCell<site::SiteApp>>,
    started_at_ms: f64,
) -> io::Result<()> {
    record_multi_surface_start(lifecycle);
    clear_surface_mounts()?;

    let header_terminal = surface_terminal(SurfaceId::Header)?;
    let body_terminal = surface_terminal(SurfaceId::Body)?;
    let footer_terminal = surface_terminal(SurfaceId::Footer)?;
    initialize_router_viewport_once(&header_router, header_terminal.size()?.into());
    initialize_router_viewport_once(&body_router, body_terminal.size()?.into());
    initialize_router_viewport_once(&footer_router, footer_terminal.size()?.into());
    let epoch = surface_epoch.get();

    draw_surface(
        header_terminal,
        SurfaceId::Header,
        header_router,
        Rc::clone(&site),
        Rc::clone(&surface_epoch),
        epoch,
        started_at_ms,
    );
    draw_surface(
        body_terminal,
        SurfaceId::Body,
        body_router,
        Rc::clone(&site),
        Rc::clone(&surface_epoch),
        epoch,
        started_at_ms,
    );
    draw_surface(
        footer_terminal,
        SurfaceId::Footer,
        footer_router,
        site,
        surface_epoch,
        epoch,
        started_at_ms,
    );

    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn register_multi_surface_key_events(
    router: Rc<InputRouter>,
    site: Rc<RefCell<site::SiteApp>>,
) -> io::Result<()> {
    let window = ratzilla::web_sys::window()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "window unavailable"))?;
    let document = window
        .document()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "document unavailable"))?;
    let closure = Closure::<dyn FnMut(_)>::new(move |event: web_sys::KeyboardEvent| {
        let viewport = router.viewport();
        let mut site = site.borrow_mut();
        let mut target = SiteSurfaceTarget {
            site: &mut site,
            surface: SurfaceId::Body,
        };
        router.handle_input_in_cells(&mut target, viewport, InputEvent::Key(event.into()));
    });

    document
        .add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref())
        .map_err(|_| io::Error::new(io::ErrorKind::Other, "failed to register keydown"))?;
    closure.forget();
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn surface_terminal(surface: SurfaceId) -> io::Result<Terminal<WebGl2Backend>> {
    let mut options = webgl_options(Some(surface.grid_id())).size(surface_pixel_size(surface)?);
    if matches!(surface, SurfaceId::Header) {
        options = options.font_atlas(site::font_atlas::hack_18());
    }

    let backend = WebGl2Backend::new_with_options(options)?;
    Terminal::new(backend)
}

#[cfg(target_arch = "wasm32")]
fn draw_surface(
    terminal: Terminal<WebGl2Backend>,
    surface: SurfaceId,
    router: Rc<InputRouter>,
    site: Rc<RefCell<site::SiteApp>>,
    surface_epoch: Rc<Cell<u32>>,
    epoch: u32,
    started_at_ms: f64,
) {
    let mut terminal = terminal;
    let callback = Rc::new(RefCell::new(None));
    *callback.borrow_mut() = Some(Closure::wrap(Box::new({
        let cb = Rc::clone(&callback);
        move || {
            if surface_epoch.get() != epoch {
                return;
            }

            if let Err(error) = terminal.draw(|frame| {
                router.set_viewport(frame.area());
                site.borrow_mut()
                    .render_surface(surface, frame, elapsed_since(started_at_ms));
            }) {
                log_surface_error(surface, "draw", &error);
            }

            request_animation_frame(cb.borrow().as_ref().unwrap());
        }
    }) as Box<dyn FnMut()>));
    request_animation_frame(callback.borrow().as_ref().unwrap());
}

#[cfg(target_arch = "wasm32")]
fn register_surface_rebuild_on_resize(
    lifecycle: Rc<RefCell<MultiSurfaceLifecycle>>,
    surface_epoch: Rc<Cell<u32>>,
    header_router: Rc<InputRouter>,
    body_router: Rc<InputRouter>,
    footer_router: Rc<InputRouter>,
    site: Rc<RefCell<site::SiteApp>>,
    started_at_ms: f64,
) -> io::Result<()> {
    let window = ratzilla::web_sys::window()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "window unavailable"))?;
    let pending_timeout = Rc::new(Cell::new(None::<i32>));
    let resize_window = window.clone();
    let closure = Closure::<dyn FnMut()>::new(move || {
        set_document_class("rebuilding-surfaces", true);
        if let Some(timeout) = pending_timeout.take() {
            resize_window.clear_timeout_with_handle(timeout);
        }

        let timeout_epoch = Rc::clone(&surface_epoch);
        let timeout_header_router = Rc::clone(&header_router);
        let timeout_body_router = Rc::clone(&body_router);
        let timeout_footer_router = Rc::clone(&footer_router);
        let timeout_site = Rc::clone(&site);
        let timeout_lifecycle = Rc::clone(&lifecycle);
        let fallback_epoch = Rc::clone(&surface_epoch);
        let fallback_lifecycle = Rc::clone(&lifecycle);
        let timeout_closure = Closure::<dyn FnMut()>::once(move || {
            timeout_epoch.set(timeout_epoch.get().wrapping_add(1));
            if let Err(error) = start_multi_surface_terminals(
                &mut timeout_lifecycle.borrow_mut(),
                Rc::clone(&timeout_epoch),
                timeout_header_router,
                timeout_body_router,
                timeout_footer_router,
                timeout_site,
                started_at_ms,
            ) {
                log_rebuild_error(&error);
            }
            set_document_class("rebuilding-surfaces", false);
        });

        match resize_window.set_timeout_with_callback_and_timeout_and_arguments_0(
            timeout_closure.as_ref().unchecked_ref(),
            180,
        ) {
            Ok(timeout) => {
                pending_timeout.set(Some(timeout));
                timeout_closure.forget();
            }
            Err(_) => {
                fallback_epoch.set(fallback_epoch.get().wrapping_add(1));
                if let Err(error) = start_multi_surface_terminals(
                    &mut fallback_lifecycle.borrow_mut(),
                    Rc::clone(&fallback_epoch),
                    Rc::clone(&header_router),
                    Rc::clone(&body_router),
                    Rc::clone(&footer_router),
                    Rc::clone(&site),
                    started_at_ms,
                ) {
                    log_rebuild_error(&error);
                }
                set_document_class("rebuilding-surfaces", false);
            }
        }
    });

    window
        .add_event_listener_with_callback("resize", closure.as_ref().unchecked_ref())
        .map_err(|_| io::Error::new(io::ErrorKind::Other, "failed to register resize rebuild"))?;
    closure.forget();
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn clear_surface_mounts() -> io::Result<()> {
    for surface in [SurfaceId::Header, SurfaceId::Body, SurfaceId::Footer] {
        surface_element(surface)?.set_inner_html("");
    }
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn surface_pixel_size(surface: SurfaceId) -> io::Result<(u32, u32)> {
    let element = surface_element(surface)?;
    let rect = element.get_bounding_client_rect();
    let width = rect.width().max(1.0).round().min(f64::from(u32::MAX)) as u32;
    let height = rect.height().max(1.0).round().min(f64::from(u32::MAX)) as u32;
    Ok((width, height))
}

#[cfg(target_arch = "wasm32")]
fn elapsed_since(started_at_ms: f64) -> Duration {
    let now_ms = ratzilla::web_sys::window()
        .and_then(|window| window.performance())
        .map(|perf| perf.now())
        .unwrap_or(started_at_ms);
    Duration::from_secs_f64(((now_ms - started_at_ms).max(0.0)) / 1000.0)
}

#[cfg(target_arch = "wasm32")]
fn request_animation_frame(callback: &Closure<dyn FnMut()>) {
    let Some(window) = ratzilla::web_sys::window() else {
        return;
    };
    let _ = window.request_animation_frame(callback.as_ref().unchecked_ref());
}

#[cfg(target_arch = "wasm32")]
fn log_surface_error(surface: SurfaceId, phase: &str, error: &io::Error) {
    web_sys::console::error_1(&JsValue::from_str(&format!(
        "multi-surface {surface:?} {phase} error: {error}"
    )));
}

#[cfg(target_arch = "wasm32")]
fn log_rebuild_error(error: &io::Error) {
    web_sys::console::error_1(&JsValue::from_str(&format!(
        "multi-surface rebuild error: {error}"
    )));
}

#[cfg(target_arch = "wasm32")]
fn set_document_class(class_name: &str, enabled: bool) {
    let Some(document) = ratzilla::web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let Some(root) = document.document_element() else {
        return;
    };

    let current = root.get_attribute("class").unwrap_or_default();
    let has_class = current.split_whitespace().any(|name| name == class_name);
    let next = match (enabled, has_class) {
        (true, false) if current.is_empty() => class_name.to_string(),
        (true, false) => format!("{current} {class_name}"),
        (false, true) => current
            .split_whitespace()
            .filter(|name| *name != class_name)
            .collect::<Vec<_>>()
            .join(" "),
        _ => return,
    };
    let _ = root.set_attribute("class", &next);
}

#[derive(Debug, Default)]
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
struct MultiSurfaceLifecycle {
    persistent_listener_registrations: u32,
    surface_starts: u32,
}

impl MultiSurfaceLifecycle {
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    fn register_persistent_listeners(&mut self) {
        self.persistent_listener_registrations =
            self.persistent_listener_registrations.saturating_add(1);
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    fn start_surfaces(&mut self) {
        self.surface_starts = self.surface_starts.saturating_add(1);
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn record_multi_surface_start(lifecycle: &mut MultiSurfaceLifecycle) {
    lifecycle.start_surfaces();
}

#[cfg(target_arch = "wasm32")]
struct SiteSurfaceTarget<'a> {
    site: &'a mut site::SiteApp,
    surface: SurfaceId,
}

#[cfg(target_arch = "wasm32")]
impl InputTarget for SiteSurfaceTarget<'_> {
    fn collect_interactive_regions(&self, viewport: Rect, out: &mut Vec<InteractiveRegion>) {
        self.site
            .collect_surface_interactive_regions(self.surface, viewport, out);
    }

    fn handle_input(&mut self, event: InputEvent, target: Option<ElementId>) {
        self.site.handle_input(event, target);
    }
}

#[derive(Clone, Debug, Default)]
struct SiteStartup {
    hero_preset: Option<String>,
    demo_step: Option<usize>,
    demo_line: Option<u16>,
}

enum RuntimeKind {
    Site(SiteStartup),
    Prototype(String),
}

enum Runtime {
    Site(site::SiteApp),
    Prototype(Box<dyn Prototype>),
}

impl Runtime {
    fn new(kind: RuntimeKind) -> Self {
        match kind {
            RuntimeKind::Site(startup) => Self::Site(site::SiteApp::with_startup_state(
                startup.hero_preset.as_deref(),
                startup.demo_step,
                startup.demo_line,
            )),
            RuntimeKind::Prototype(name) => Self::Prototype(
                prototype_by_name(&name)
                    .expect("prototype names are validated before constructing the runtime"),
            ),
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Site(site) => site.name(),
            Self::Prototype(prototype) => prototype.name(),
        }
    }

    fn render(&mut self, frame: &mut Frame, elapsed: Duration) {
        match self {
            Self::Site(site) => site.render(frame, elapsed),
            Self::Prototype(prototype) => prototype.render(frame, elapsed),
        }
    }

    fn render_pane(
        &mut self,
        frame: &mut Frame,
        full_viewport: Rect,
        pane_id: &str,
        elapsed: Duration,
    ) -> io::Result<()> {
        match self {
            Self::Site(site) => site.render_pane(frame, full_viewport, pane_id, elapsed),
            Self::Prototype(prototype) => {
                prototype.render_pane(frame, full_viewport, pane_id, elapsed)
            }
        }
    }

    fn pane_rect(&self, full_viewport: Rect, pane_id: &str) -> Option<Rect> {
        match self {
            Self::Site(site) => site.pane_rect(full_viewport, pane_id),
            Self::Prototype(prototype) => prototype.pane_rect(full_viewport, pane_id),
        }
    }
}

impl InputTarget for Runtime {
    fn collect_interactive_regions(&self, viewport: Rect, out: &mut Vec<InteractiveRegion>) {
        match self {
            Self::Site(site) => site.collect_interactive_regions(viewport, out),
            Self::Prototype(prototype) => prototype.collect_interactive_regions(viewport, out),
        }
    }

    fn handle_input(&mut self, event: InputEvent, target: Option<ElementId>) {
        match self {
            Self::Site(site) => site.handle_input(event, target),
            Self::Prototype(prototype) => prototype.handle_input(event, target),
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn register_wheel_events(router: Rc<InputRouter>, runtime: Rc<RefCell<Runtime>>) -> io::Result<()> {
    let window = ratzilla::web_sys::window()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "window unavailable"))?;
    let document = window
        .document()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "document unavailable"))?;
    let options = AddEventListenerOptions::new();
    options.set_passive(false);

    let closure = Closure::<dyn FnMut(_)>::new(move |event: WebWheelEvent| {
        event.prevent_default();
        let input = WheelEvent {
            x: event.client_x().max(0) as u16,
            y: event.client_y().max(0) as u16,
            delta_y: event.delta_y() as f32,
        };
        router.handle_input(&mut *runtime.borrow_mut(), InputEvent::Wheel(input));
    });

    document
        .add_event_listener_with_callback_and_add_event_listener_options(
            "wheel",
            closure.as_ref().unchecked_ref(),
            &options,
        )
        .map_err(|_| io::Error::new(io::ErrorKind::Other, "failed to register wheel listener"))?;
    closure.forget();
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn register_surface_mouse_events(
    surface: SurfaceId,
    router: Rc<InputRouter>,
    site: Rc<RefCell<site::SiteApp>>,
) -> io::Result<()> {
    let element = surface_element(surface)?;
    let event_element = element.clone();
    let closure = Closure::<dyn FnMut(_)>::new(move |event: WebMouseEvent| {
        event.prevent_default();
        event.stop_propagation();
        let rect = event_element.get_bounding_client_rect();
        let event_kind: ratzilla::event::MouseEventKind = event.type_().into();
        let input = ratzilla::event::MouseEvent {
            button: if event_kind == ratzilla::event::MouseEventKind::Moved {
                ratzilla::event::MouseButton::Unidentified
            } else {
                event.button().into()
            },
            event: event_kind,
            x: local_event_x(&event, &rect),
            y: local_event_y(&event, &rect),
            ctrl: event.ctrl_key(),
            alt: event.alt_key(),
            shift: event.shift_key(),
        };

        let viewport = router.viewport();
        let mut site = site.borrow_mut();
        let mut target = SiteSurfaceTarget {
            site: &mut site,
            surface,
        };
        router.handle_input_in_pixels(
            &mut target,
            viewport,
            InputEvent::Mouse(input),
            rect.width(),
            rect.height(),
        );
    });

    element
        .add_event_listener_with_callback("mousemove", closure.as_ref().unchecked_ref())
        .map_err(|_| io::Error::new(io::ErrorKind::Other, "failed to register mousemove"))?;
    element
        .add_event_listener_with_callback("mousedown", closure.as_ref().unchecked_ref())
        .map_err(|_| io::Error::new(io::ErrorKind::Other, "failed to register mousedown"))?;
    element
        .add_event_listener_with_callback("mouseup", closure.as_ref().unchecked_ref())
        .map_err(|_| io::Error::new(io::ErrorKind::Other, "failed to register mouseup"))?;

    closure.forget();
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn register_surface_wheel_events(
    surface: SurfaceId,
    router: Rc<InputRouter>,
    site: Rc<RefCell<site::SiteApp>>,
) -> io::Result<()> {
    let element = surface_element(surface)?;
    let event_element = element.clone();
    let options = AddEventListenerOptions::new();
    options.set_passive(false);

    let closure = Closure::<dyn FnMut(_)>::new(move |event: WebWheelEvent| {
        event.prevent_default();
        let rect = event_element.get_bounding_client_rect();
        let input = WheelEvent {
            x: local_wheel_x(&event, &rect),
            y: local_wheel_y(&event, &rect),
            delta_y: event.delta_y() as f32,
        };

        let viewport = router.viewport();
        let mut site = site.borrow_mut();
        let mut target = SiteSurfaceTarget {
            site: &mut site,
            surface,
        };
        router.handle_input_in_pixels(
            &mut target,
            viewport,
            InputEvent::Wheel(input),
            rect.width(),
            rect.height(),
        );
    });

    element
        .add_event_listener_with_callback_and_add_event_listener_options(
            "wheel",
            closure.as_ref().unchecked_ref(),
            &options,
        )
        .map_err(|_| io::Error::new(io::ErrorKind::Other, "failed to register wheel"))?;
    closure.forget();
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn surface_element(surface: SurfaceId) -> io::Result<web_sys::Element> {
    let window = ratzilla::web_sys::window()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "window unavailable"))?;
    let document = window
        .document()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "document unavailable"))?;
    document
        .get_element_by_id(surface.grid_id())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("missing multi-surface mount element: {}", surface.grid_id()),
            )
        })
}

#[cfg(target_arch = "wasm32")]
fn local_event_x(event: &WebMouseEvent, rect: &web_sys::DomRect) -> u32 {
    local_event_coord(
        event.offset_x() as f64,
        event.client_x() as f64,
        rect.left(),
        rect.width(),
    )
}

#[cfg(target_arch = "wasm32")]
fn local_event_y(event: &WebMouseEvent, rect: &web_sys::DomRect) -> u32 {
    local_event_coord(
        event.offset_y() as f64,
        event.client_y() as f64,
        rect.top(),
        rect.height(),
    )
}

#[cfg(target_arch = "wasm32")]
fn local_wheel_x(event: &WebWheelEvent, rect: &web_sys::DomRect) -> u16 {
    local_coord(event.client_x() as f64, rect.left(), rect.width()).min(u32::from(u16::MAX)) as u16
}

#[cfg(target_arch = "wasm32")]
fn local_wheel_y(event: &WebWheelEvent, rect: &web_sys::DomRect) -> u16 {
    local_coord(event.client_y() as f64, rect.top(), rect.height()).min(u32::from(u16::MAX)) as u16
}

#[cfg(target_arch = "wasm32")]
fn local_event_coord(offset: f64, client: f64, start: f64, extent: f64) -> u32 {
    if offset.is_finite() && offset >= 0.0 && offset <= extent.max(0.0) {
        return offset.floor() as u32;
    }

    local_coord(client, start, extent)
}

#[cfg(target_arch = "wasm32")]
fn local_coord(client: f64, start: f64, extent: f64) -> u32 {
    (client - start).clamp(0.0, extent.max(0.0)).floor() as u32
}

fn handle_snapshot_cli(runtime: &mut Runtime, args: &[String]) -> io::Result<bool> {
    if args.is_empty() || args[0] != "snapshot" {
        return Ok(false);
    }

    let output = match args.get(1).map(String::as_str) {
        Some("full") => {
            let width = parse_u16_arg(args.get(2), "width")?;
            let height = parse_u16_arg(args.get(3), "height")?;
            ui::snapshot::snapshot_frame(width, height, |frame| {
                runtime.render(frame, Duration::ZERO);
            })?
        }
        Some("inspect") => {
            let width = parse_u16_arg(args.get(2), "width")?;
            let height = parse_u16_arg(args.get(3), "height")?;
            let target = args.get(4).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "missing inspector target")
            })?;
            let property = args
                .get(5)
                .map(|value| {
                    value.parse::<usize>().map_err(|_| {
                        io::Error::new(io::ErrorKind::InvalidInput, "invalid inspector property")
                    })
                })
                .transpose()?
                .unwrap_or(0);
            let explanation_selected_node = parse_optional_explanation_selected_node(args.get(6))?;
            let cta_snapshot = parse_optional_cta_snapshot(args.get(6), args.get(7), args.get(8))?;
            snapshot_runtime_inspector(
                runtime,
                width,
                height,
                target,
                property,
                explanation_selected_node,
                cta_snapshot,
            )?
        }
        Some("pane") => {
            let width = parse_u16_arg(args.get(2), "width")?;
            let height = parse_u16_arg(args.get(3), "height")?;
            let pane = args
                .get(4)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing pane id"))?;
            let explanation_selected_node = parse_optional_explanation_selected_node(args.get(5))?;
            let cta_snapshot = parse_optional_cta_snapshot(args.get(5), args.get(6), args.get(7))?;
            snapshot_runtime_pane(
                runtime,
                width,
                height,
                pane,
                Duration::ZERO,
                explanation_selected_node,
                cta_snapshot,
            )?
        }
        Some("surface") => {
            let surface = parse_surface_arg(args.get(2))?;
            let width = parse_u16_arg(args.get(3), "width")?;
            let height = parse_u16_arg(args.get(4), "height")?;
            snapshot_site_surface(runtime, surface, width, height, Duration::ZERO)?
        }
        Some("anim") => {
            let width = parse_u16_arg(args.get(2), "width")?;
            let height = parse_u16_arg(args.get(3), "height")?;
            let pane = args
                .get(4)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing pane id"))?;
            let frames = parse_frame_list(args.get(5))?;
            snapshot_runtime_animation(runtime, width, height, pane, &frames)?
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "usage: snapshot <full|inspect|pane|surface|anim> ...",
            ));
        }
    };

    print!("{output}");
    Ok(true)
}

fn parse_surface_arg(value: Option<&String>) -> io::Result<SurfaceId> {
    match value.map(String::as_str) {
        Some("header") => Ok(SurfaceId::Header),
        Some("body") => Ok(SurfaceId::Body),
        Some("footer") => Ok(SurfaceId::Footer),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "unknown surface: expected header, body, or footer",
        )),
    }
}

fn snapshot_site_surface(
    runtime: &mut Runtime,
    surface: SurfaceId,
    width: u16,
    height: u16,
    elapsed: Duration,
) -> io::Result<String> {
    match runtime {
        Runtime::Site(site) => ui::snapshot::snapshot_frame(width, height, |frame| {
            site.render_surface(surface, frame, elapsed);
        }),
        Runtime::Prototype(_) => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "surface snapshots are only implemented for the production site runtime",
        )),
    }
}

fn snapshot_runtime_inspector(
    runtime: &mut Runtime,
    width: u16,
    height: u16,
    target: &str,
    property: usize,
    explanation_selected_node: Option<usize>,
    cta_snapshot: Option<CtaSnapshotState>,
) -> io::Result<String> {
    let target = parse_inspector_target(target)?;
    let viewport = Rect::new(0, 0, width, height);
    match runtime {
        Runtime::Site(site) => {
            if target == ElementId::SECTION_EXPLANATION
                && !site.configure_explanation_snapshot(viewport, explanation_selected_node)
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "invalid explanation snapshot state",
                ));
            }
            if target == ElementId::SECTION_CTA {
                let cta_snapshot = cta_snapshot.unwrap_or(CtaSnapshotState {
                    layout_variant: None,
                    copy_variant: None,
                    footer_variant: None,
                });
                if !site.configure_cta_snapshot(
                    viewport,
                    cta_snapshot.layout_variant,
                    cta_snapshot.copy_variant,
                    cta_snapshot.footer_variant,
                ) {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "invalid CTA snapshot state",
                    ));
                }
            }
            if !site.show_inspector_for_snapshot_in_viewport(target, property, viewport) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("target is not inspectable: {}", target.path()),
                ));
            }
        }
        Runtime::Prototype(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "inspector snapshots are only implemented for the production site runtime",
            ));
        }
    }

    ui::snapshot::snapshot_frame(width, height, |frame| {
        runtime.render(frame, Duration::ZERO);
    })
}

fn parse_inspector_target(target: &str) -> io::Result<ElementId> {
    let id = match target {
        "header" => ElementId::HEADER,
        "hero" | "section.hero" => ElementId::SECTION_HERO,
        "section.demo" | "demo-section" => ElementId::SECTION_DEMO,
        "section.explanation" | "explanation-section" | "explanation" => {
            ElementId::SECTION_EXPLANATION
        }
        "section.cta" | "cta-section" | "cta" => ElementId::SECTION_CTA,
        "nav" | "header.nav" => ElementId::HEADER_NAV,
        "footer" => ElementId::FOOTER,
        "product" | "nav.product" => ElementId::NAV_PRODUCT,
        "demo" | "nav.demo" => ElementId::NAV_DEMO,
        "evals" | "nav.evals" => ElementId::NAV_EVALS,
        "github" | "nav.github" => ElementId::NAV_GITHUB,
        "license" | "nav.license" => ElementId::NAV_LICENSE,
        "contact" | "nav.contact" => ElementId::NAV_CONTACT,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "unknown inspector target: expected header, hero, section.demo, section.explanation, section.cta, nav, footer, product, demo, evals, github, license, contact",
            ));
        }
    };
    Ok(id)
}

fn snapshot_runtime_pane(
    runtime: &mut Runtime,
    width: u16,
    height: u16,
    pane_id: &str,
    elapsed: Duration,
    explanation_selected_node: Option<usize>,
    cta_snapshot: Option<CtaSnapshotState>,
) -> io::Result<String> {
    let full_viewport = Rect::new(0, 0, width, height);
    if pane_id == "explanation" {
        match runtime {
            Runtime::Site(site) => {
                if !site.configure_explanation_snapshot(full_viewport, explanation_selected_node) {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "invalid explanation snapshot state",
                    ));
                }
            }
            Runtime::Prototype(_) if explanation_selected_node.is_some() => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "explanation snapshot state is only implemented for the production site runtime",
                ));
            }
            Runtime::Prototype(_) => {}
        }
    }
    if pane_id == "cta" {
        match runtime {
            Runtime::Site(site) => {
                let cta_snapshot = cta_snapshot.unwrap_or(CtaSnapshotState {
                    layout_variant: None,
                    copy_variant: None,
                    footer_variant: None,
                });
                if !site.configure_cta_snapshot(
                    full_viewport,
                    cta_snapshot.layout_variant,
                    cta_snapshot.copy_variant,
                    cta_snapshot.footer_variant,
                ) {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "invalid CTA snapshot state",
                    ));
                }
            }
            Runtime::Prototype(_) if cta_snapshot.is_some() => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "CTA snapshot state is only implemented for the production site runtime",
                ));
            }
            Runtime::Prototype(_) => {}
        }
    }
    let rect = runtime.pane_rect(full_viewport, pane_id).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("unknown pane id for {}: {pane_id}", runtime.name()),
        )
    })?;

    let mut render_result = Ok(());
    let output = ui::snapshot::snapshot_frame(rect.width, rect.height, |frame| {
        render_result = runtime.render_pane(frame, full_viewport, pane_id, elapsed);
    })?;
    render_result?;
    Ok(output)
}

#[derive(Clone, Copy)]
struct CtaSnapshotState {
    layout_variant: Option<u16>,
    copy_variant: Option<u16>,
    footer_variant: Option<u16>,
}

fn parse_optional_cta_snapshot(
    layout: Option<&String>,
    copy: Option<&String>,
    footer: Option<&String>,
) -> io::Result<Option<CtaSnapshotState>> {
    let Some(layout_variant) = parse_optional_u16(layout)? else {
        return Ok(None);
    };
    Ok(Some(CtaSnapshotState {
        layout_variant: Some(layout_variant),
        copy_variant: parse_optional_u16(copy)?,
        footer_variant: parse_optional_u16(footer)?,
    }))
}

fn parse_optional_u16(value: Option<&String>) -> io::Result<Option<u16>> {
    match value {
        Some(value) => value.parse::<u16>().map(Some).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid numeric snapshot value",
            )
        }),
        None => Ok(None),
    }
}

fn snapshot_runtime_animation(
    runtime: &mut Runtime,
    width: u16,
    height: u16,
    pane_id: &str,
    frames: &[Duration],
) -> io::Result<String> {
    let mut output = String::new();
    for (index, elapsed) in frames.iter().enumerate() {
        if index > 0 {
            output.push('\n');
        }
        output.push_str(&format!(
            "=== {}:{} @ {}ms ===\n",
            runtime.name(),
            pane_id,
            elapsed.as_millis()
        ));
        output.push_str(&snapshot_runtime_pane(
            runtime, width, height, pane_id, *elapsed, None, None,
        )?);
    }
    Ok(output)
}

fn parse_optional_explanation_selected_node(value: Option<&String>) -> io::Result<Option<usize>> {
    match value.map(String::as_str) {
        None => Ok(None),
        Some("none") => Ok(None),
        Some(value) => value.parse::<usize>().map(Some).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid explanation selected node: expected integer or 'none'",
            )
        }),
    }
}

fn resolve_runtime_kind(args: &[String]) -> io::Result<RuntimeKind> {
    if let Some(explicit) = parse_cli_prototype_name(args) {
        if prototype_by_name(&explicit).is_some() {
            return Ok(RuntimeKind::Prototype(explicit));
        }
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("unknown prototype: {explicit}"),
        ));
    }

    if let Some(browser_name) = current_browser_prototype_name() {
        if prototype_by_name(&browser_name).is_some() {
            return Ok(RuntimeKind::Prototype(browser_name));
        }
    }

    Ok(RuntimeKind::Site(initial_site_startup(args)))
}

fn initial_site_startup(args: &[String]) -> SiteStartup {
    SiteStartup {
        hero_preset: parse_cli_hero_preset(args).or_else(|| {
            #[cfg(target_arch = "wasm32")]
            {
                current_browser_hero_preset()
            }

            #[cfg(not(target_arch = "wasm32"))]
            {
                None
            }
        }),
        demo_step: parse_cli_demo_step(args).or_else(|| {
            #[cfg(target_arch = "wasm32")]
            {
                current_browser_demo_step()
            }

            #[cfg(not(target_arch = "wasm32"))]
            {
                None
            }
        }),
        demo_line: parse_cli_demo_line(args).or_else(|| {
            #[cfg(target_arch = "wasm32")]
            {
                current_browser_demo_line()
            }

            #[cfg(not(target_arch = "wasm32"))]
            {
                None
            }
        }),
    }
}

fn parse_cli_hero_preset(args: &[String]) -> Option<String> {
    let mut index = 0;
    while index < args.len() {
        if args[index] == "--hero" {
            return args.get(index + 1).cloned();
        }
        index += 1;
    }
    None
}

fn parse_cli_demo_step(args: &[String]) -> Option<usize> {
    let mut index = 0;
    while index < args.len() {
        if args[index] == "--demo-step" {
            return args
                .get(index + 1)
                .and_then(|value| value.parse::<usize>().ok());
        }
        index += 1;
    }
    None
}

fn parse_cli_demo_line(args: &[String]) -> Option<u16> {
    let mut index = 0;
    while index < args.len() {
        if args[index] == "--demo-line" {
            return args
                .get(index + 1)
                .and_then(|value| value.parse::<u16>().ok());
        }
        index += 1;
    }
    None
}

fn parse_cli_prototype_name(args: &[String]) -> Option<String> {
    let mut index = 0;
    while index < args.len() {
        if args[index] == "--prototype" {
            return args.get(index + 1).cloned();
        }
        index += 1;
    }
    None
}

fn current_browser_prototype_name() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let window = web_sys::window()?;
        let location = window.location();
        let search = location.search().ok()?;
        let hash = location.hash().ok().unwrap_or_default();
        parse_browser_prototype_name(&search, &hash)
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
fn parse_browser_prototype_name(search: &str, hash: &str) -> Option<String> {
    parse_search_param(search, "prototype").or_else(|| parse_hash_param(hash, "prototype"))
}

#[cfg(any(test, target_arch = "wasm32"))]
fn parse_search_param(search: &str, key: &str) -> Option<String> {
    let trimmed = search.trim_start_matches('?');
    trimmed.split('&').find_map(|entry| {
        let (name, value) = entry.split_once('=')?;
        (name == key).then(|| value.to_owned())
    })
}

#[cfg(any(test, target_arch = "wasm32"))]
fn parse_hash_param(hash: &str, key: &str) -> Option<String> {
    let trimmed = hash.trim_start_matches('#');
    if trimmed.is_empty() {
        return None;
    }

    if trimmed.contains('=') {
        return parse_search_param(trimmed, key);
    }

    Some(trimmed.to_owned())
}

fn strip_prototype_args(args: &[String]) -> Vec<String> {
    let mut filtered = Vec::with_capacity(args.len());
    let mut index = 0;
    while index < args.len() {
        if matches!(
            args[index].as_str(),
            "--prototype" | "--hero" | "--demo-step" | "--demo-line"
        ) {
            index += 2;
            continue;
        }
        filtered.push(args[index].clone());
        index += 1;
    }
    filtered
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_snapshot_contains_primary_panels() {
        let prototype = prototype_by_name("dashboard_hero_v1").unwrap();
        let snapshot =
            ui::snapshot::snapshot_full(prototype.as_ref(), 100, 32, Duration::ZERO).unwrap();
        assert!(snapshot.contains("Product"));
        assert!(snapshot.contains("Proof"));
        assert!(snapshot.contains("Chart"));
    }

    #[test]
    fn pane_snapshot_uses_real_layout_rect() {
        let prototype = prototype_by_name("dashboard_hero_v1").unwrap();
        let snapshot =
            ui::snapshot::snapshot_pane(prototype.as_ref(), 100, 32, "proof-chart", Duration::ZERO)
                .unwrap();
        assert!(snapshot.contains("Chart"));
        assert!(!snapshot.contains("Selected Instances"));
    }

    #[test]
    fn animated_chart_frames_change_over_time() {
        let prototype = prototype_by_name("dashboard_hero_v1").unwrap();
        let first = ui::snapshot::snapshot_pane(
            prototype.as_ref(),
            100,
            32,
            "proof-chart",
            Duration::from_millis(0),
        )
        .unwrap();
        let later = ui::snapshot::snapshot_pane(
            prototype.as_ref(),
            100,
            32,
            "proof-chart",
            Duration::from_millis(500),
        )
        .unwrap();
        assert_ne!(first, later);
    }

    #[test]
    fn bar_chart_studies_animated_frames_change_over_time() {
        let prototype = prototype_by_name("bar_chart_studies_v1").unwrap();
        let first = ui::snapshot::snapshot_pane(
            prototype.as_ref(),
            100,
            120,
            "studies",
            Duration::from_millis(0),
        )
        .unwrap();
        let later = ui::snapshot::snapshot_pane(
            prototype.as_ref(),
            100,
            120,
            "studies",
            Duration::from_millis(700),
        )
        .unwrap();
        assert_ne!(first, later);
    }

    #[test]
    fn explanation_pane_snapshot_supports_selected_node_state() {
        let mut runtime = Runtime::Site(site::SiteApp::new());
        let default = snapshot_runtime_pane(
            &mut runtime,
            140,
            60,
            "explanation",
            Duration::ZERO,
            None,
            None,
        )
        .unwrap();
        let selected = snapshot_runtime_pane(
            &mut runtime,
            140,
            60,
            "explanation",
            Duration::ZERO,
            Some(4),
            None,
        )
        .unwrap();

        assert_ne!(default, selected);
        assert!(selected.contains("node"));
    }

    #[test]
    fn browser_query_selects_prototype() {
        assert_eq!(
            parse_browser_prototype_name("?prototype=operator_brief_v1", ""),
            Some("operator_brief_v1".to_owned())
        );
    }

    #[test]
    fn browser_hash_supports_plain_name_or_key_value() {
        assert_eq!(
            parse_browser_prototype_name("", "#operator_brief_v1"),
            Some("operator_brief_v1".to_owned())
        );
        assert_eq!(
            parse_browser_prototype_name("", "#prototype=dashboard_hero_v1"),
            Some("dashboard_hero_v1".to_owned())
        );
    }

    #[test]
    fn multi_surface_restarts_do_not_register_persistent_listeners() {
        let mut lifecycle = MultiSurfaceLifecycle::default();

        lifecycle.register_persistent_listeners();
        record_multi_surface_start(&mut lifecycle);
        record_multi_surface_start(&mut lifecycle);
        record_multi_surface_start(&mut lifecycle);

        assert_eq!(lifecycle.persistent_listener_registrations, 1);
        assert_eq!(lifecycle.surface_starts, 3);
    }

    #[test]
    fn initialize_router_viewport_once_sets_empty_router() {
        let router = InputRouter::new();
        let viewport = Rect::new(0, 0, 140, 54);

        initialize_router_viewport_once(&router, viewport);

        assert_eq!(router.viewport(), viewport);
    }

    #[test]
    fn initialize_router_viewport_once_preserves_existing_router_viewport() {
        let router = InputRouter::new();
        let initial = Rect::new(0, 0, 140, 54);
        let replacement = Rect::new(0, 0, 120, 40);
        router.set_viewport(initial);

        initialize_router_viewport_once(&router, replacement);

        assert_eq!(router.viewport(), initial);
    }
}
