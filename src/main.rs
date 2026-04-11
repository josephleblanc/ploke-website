mod site;
mod ui;

use std::{cell::RefCell, env, io, rc::Rc, time::Duration};

use ratatui::Terminal;
use ratatui::{layout::Rect, Frame};
use ratzilla::{
    backend::webgl2::{SelectionMode, WebGl2Backend, WebGl2BackendOptions},
    WebRenderer,
};
use ui::contracts::Prototype;
#[cfg(target_arch = "wasm32")]
use ui::input::WheelEvent;
use ui::input::{ElementId, InputEvent, InputRouter, InputTarget, InteractiveRegion};
use ui::prototypes::prototype_by_name;
use ui::snapshot::{parse_frame_list, parse_u16_arg};
#[cfg(target_arch = "wasm32")]
use web_sys::{
    wasm_bindgen::{prelude::Closure, JsCast},
    AddEventListenerOptions, WheelEvent as WebWheelEvent,
};

fn main() -> io::Result<()> {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    let runtime_kind = resolve_runtime_kind(&raw_args)?;
    let args = strip_prototype_args(&raw_args);
    let runtime = Rc::new(RefCell::new(Runtime::new(runtime_kind)));

    if handle_snapshot_cli(&mut runtime.borrow_mut(), &args)? {
        return Ok(());
    }

    let backend = WebGl2Backend::new_with_options(
        WebGl2BackendOptions::new()
            .enable_hyperlinks()
            .enable_mouse_selection_with_mode(SelectionMode::Linear),
    )?;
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

enum RuntimeKind {
    Site,
    Prototype(String),
}

enum Runtime {
    Site(site::SiteApp),
    Prototype(Box<dyn Prototype>),
}

impl Runtime {
    fn new(kind: RuntimeKind) -> Self {
        match kind {
            RuntimeKind::Site => Self::Site(site::SiteApp::new()),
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
            snapshot_runtime_inspector(runtime, width, height, target, property)?
        }
        Some("pane") => {
            let width = parse_u16_arg(args.get(2), "width")?;
            let height = parse_u16_arg(args.get(3), "height")?;
            let pane = args
                .get(4)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing pane id"))?;
            snapshot_runtime_pane(runtime, width, height, pane, Duration::ZERO)?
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
                "usage: snapshot <full|inspect|pane|anim> ...",
            ));
        }
    };

    print!("{output}");
    Ok(true)
}

fn snapshot_runtime_inspector(
    runtime: &mut Runtime,
    width: u16,
    height: u16,
    target: &str,
    property: usize,
) -> io::Result<String> {
    let target = parse_inspector_target(target)?;
    match runtime {
        Runtime::Site(site) => {
            if !site.show_inspector_for_snapshot(target, property) {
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
                "unknown inspector target: expected header, footer, product, demo, evals, github, license, contact",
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
) -> io::Result<String> {
    let full_viewport = Rect::new(0, 0, width, height);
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
            runtime, width, height, pane_id, *elapsed,
        )?);
    }
    Ok(output)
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

    Ok(RuntimeKind::Site)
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
        if args[index] == "--prototype" {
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
}
