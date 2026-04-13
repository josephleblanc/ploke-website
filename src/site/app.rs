use std::{io, time::Duration};

use ratatui::{
    layout::Rect,
    style::Style,
    widgets::{Block, Clear},
    Frame,
};
use ratzilla::event::{KeyCode, KeyEvent, MouseEventKind};

use crate::{
    site::{
        components::{footer::render_footer, header_nav::SiteHeaderNav, section::section_index},
        data::SiteData,
        pages::home::HomePage,
        route::Route,
        shell::SiteShell,
        surface::SurfaceId,
    },
    ui::{
        chrome::colors,
        input::{ElementId, InputEvent, InteractiveRegion},
    },
};

pub struct SiteApp {
    route: Route,
    data: SiteData,
    shell: SiteShell,
    home: HomePage,
    header_nav: SiteHeaderNav,
    selected: Option<ElementId>,
    inspector_property: usize,
    inspector_offset_y: u16,
    last_body_area: Rect,
}

impl SiteApp {
    pub fn new() -> Self {
        Self::with_startup_state(None, None, None)
    }

    pub fn with_hero_preset(hero_preset: Option<&str>) -> Self {
        Self::with_startup_state(hero_preset, None, None)
    }

    pub fn with_startup_state(
        hero_preset: Option<&str>,
        demo_step: Option<usize>,
        demo_connector_style_index: Option<u16>,
    ) -> Self {
        Self {
            route: Route::Home,
            data: SiteData,
            shell: SiteShell::new(),
            home: HomePage::with_startup_state(hero_preset, demo_step, demo_connector_style_index),
            header_nav: SiteHeaderNav::new(),
            selected: None,
            inspector_property: 0,
            inspector_offset_y: 0,
            last_body_area: Rect::default(),
        }
    }

    pub fn name(&self) -> &'static str {
        "site"
    }

    pub fn render(&mut self, frame: &mut Frame, elapsed: Duration) {
        let viewport = frame.area();
        frame.render_widget(
            Block::new().style(Style::default().bg(colors::BG)),
            viewport,
        );

        let outer = self.shell.outer_block();
        frame.render_widget(outer, viewport);

        let layout = self.shell.layout(viewport);
        match self.route {
            Route::Home => {
                self.header_nav.render(
                    frame,
                    layout.header,
                    self.home.active_section(layout.body),
                    self.selected,
                );
                self.home.render(frame, layout.body, elapsed);
                render_footer(
                    frame,
                    layout.footer,
                    self.home.scroll(),
                    self.home.max_scroll(layout.body),
                );
            }
        }
        self.render_inspector(frame, layout.shell);

        let _ = &self.data;
    }

    pub fn render_surface(&mut self, surface: SurfaceId, frame: &mut Frame, elapsed: Duration) {
        let area = frame.area();
        frame.render_widget(Block::new().style(Style::default().bg(colors::BG)), area);

        match surface {
            SurfaceId::Header => {
                let body_area = self.last_body_area_or(area);
                self.header_nav.render(
                    frame,
                    area,
                    self.home.active_section(body_area),
                    self.selected,
                );
            }
            SurfaceId::Body => {
                self.last_body_area = area;
                match self.route {
                    Route::Home => self.home.render(frame, area, elapsed),
                }
                self.render_inspector(frame, area);
            }
            SurfaceId::Footer => {
                let body_area = self.last_body_area_or(area);
                render_footer(
                    frame,
                    area,
                    self.home.scroll(),
                    self.home.max_scroll(body_area),
                );
            }
        }

        let _ = &self.data;
    }

    pub fn render_pane(
        &mut self,
        frame: &mut Frame,
        full_viewport: Rect,
        pane_id: &str,
        _elapsed: Duration,
    ) -> io::Result<()> {
        let area = frame.area();
        frame.render_widget(Block::new().style(Style::default().bg(colors::BG)), area);

        let layout = self.shell.layout(full_viewport);
        match pane_id {
            "header" => self.header_nav.render(frame, area, "hero", None),
            "footer" => render_footer(frame, area, 0, 0),
            id if self.home.render_pane(frame, area, id, _elapsed) => {}
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown site pane id: expected header, body, footer, hero, demo, explanation, evals, cta",
                ));
            }
        }

        let _ = layout;
        Ok(())
    }

    pub fn pane_rect(&self, full_viewport: Rect, pane_id: &str) -> Option<Rect> {
        let layout = self.shell.layout(full_viewport);
        match pane_id {
            "header" => Some(layout.header),
            "body" => Some(layout.body),
            "footer" => Some(layout.footer),
            id if section_index(id).is_some() => Some(layout.body),
            _ => None,
        }
    }

    pub fn collect_interactive_regions(&self, viewport: Rect, out: &mut Vec<InteractiveRegion>) {
        let layout = self.shell.layout(viewport);
        self.home
            .collect_interactive_regions(layout.body, layout.body, out);
        out.push(
            InteractiveRegion::new(ElementId::BODY, layout.body)
                .focusable()
                .scrollable()
                .primary(),
        );
        self.header_nav
            .collect_interactive_regions(layout.header, out);
        out.push(InteractiveRegion::new(ElementId::HEADER, layout.header).focusable());
        out.push(InteractiveRegion::new(ElementId::FOOTER, layout.footer).focusable());
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn collect_surface_interactive_regions(
        &self,
        surface: SurfaceId,
        viewport: Rect,
        out: &mut Vec<InteractiveRegion>,
    ) {
        match surface {
            SurfaceId::Header => {
                self.header_nav.collect_interactive_regions(viewport, out);
                out.push(InteractiveRegion::new(ElementId::HEADER, viewport).focusable());
            }
            SurfaceId::Body => {
                self.home
                    .collect_interactive_regions(viewport, viewport, out);
                out.push(
                    InteractiveRegion::new(ElementId::BODY, viewport)
                        .focusable()
                        .scrollable()
                        .primary(),
                );
            }
            SurfaceId::Footer => {
                out.push(InteractiveRegion::new(ElementId::FOOTER, viewport).focusable());
            }
        }
    }

    pub fn handle_input(&mut self, event: InputEvent, target: Option<ElementId>) {
        match event {
            InputEvent::Key(key_event) if self.selected.is_some() => {
                self.handle_inspector_key(key_event);
            }
            InputEvent::Mouse(mouse_event)
                if target.is_some_and(|id| self.is_inspectable(id))
                    && mouse_event.event == MouseEventKind::Pressed =>
            {
                if self.selected != target {
                    self.inspector_property = 0;
                }
                self.selected = target;
            }
            InputEvent::Mouse(mouse_event)
                if mouse_event.event == MouseEventKind::Pressed && target.is_none() =>
            {
                self.selected = None;
                self.inspector_property = 0;
            }
            event => self.home.handle_input(event, target),
        }
    }

    pub fn show_inspector_for_snapshot(&mut self, selected: ElementId, property: usize) -> bool {
        if !self.is_inspectable(selected) {
            return false;
        }

        self.selected = Some(selected);
        self.inspector_property = property % self.selected_property_count().max(1);
        true
    }

    pub fn explanation_selected_node(&self) -> Option<usize> {
        self.home.explanation_selected_node()
    }

    pub fn configure_explanation_snapshot(
        &mut self,
        viewport: Rect,
        selected_node: Option<usize>,
    ) -> bool {
        let layout = self.shell.layout(viewport);
        self.last_body_area = layout.body;
        let scrolled = self.home.scroll_to_section("explanation", layout.body);
        let selected = self.home.set_explanation_selected_node(selected_node);
        scrolled && selected
    }

    pub fn configure_cta_snapshot(
        &mut self,
        viewport: Rect,
        layout_variant: Option<u16>,
        copy_variant: Option<u16>,
        footer_variant: Option<u16>,
    ) -> bool {
        let layout = self.shell.layout(viewport);
        self.last_body_area = layout.body;
        let scrolled = self.home.scroll_to_section("cta", layout.body);
        let configured = self
            .home
            .set_cta_state(layout_variant, copy_variant, footer_variant);
        scrolled && configured
    }

    pub fn show_inspector_for_snapshot_in_viewport(
        &mut self,
        selected: ElementId,
        property: usize,
        viewport: Rect,
    ) -> bool {
        if selected == ElementId::SECTION_DEMO {
            let layout = self.shell.layout(viewport);
            self.last_body_area = layout.body;
            let _ = self.home.scroll_to_section("demo", layout.body);
        } else if selected == ElementId::SECTION_EXPLANATION {
            let layout = self.shell.layout(viewport);
            self.last_body_area = layout.body;
            let _ = self.home.scroll_to_section("explanation", layout.body);
        } else if selected == ElementId::SECTION_CTA {
            let layout = self.shell.layout(viewport);
            self.last_body_area = layout.body;
            let _ = self.home.scroll_to_section("cta", layout.body);
        }

        self.show_inspector_for_snapshot(selected, property)
    }

    fn render_inspector(&self, frame: &mut Frame, shell_area: Rect) {
        let Some(selected) = self.selected else {
            return;
        };
        let width = shell_area.width.min(42);
        let height = (self.selected_property_count() as u16)
            .saturating_mul(2)
            .saturating_add(10)
            .min(shell_area.height);
        let max_y_offset = shell_area.height.saturating_sub(height);
        let y_offset = self.inspector_offset_y.min(max_y_offset);
        let area = Rect::new(
            shell_area.x + shell_area.width.saturating_sub(width),
            shell_area.y.saturating_add(y_offset),
            width,
            height,
        );

        frame.render_widget(Clear, area);
        if selected == self.header_nav.inspect_id() {
            self.header_nav
                .render_inspector(frame, area, self.inspector_property);
        } else if self.header_nav.button(selected).is_some() {
            self.header_nav
                .render_button_inspector(frame, area, selected, self.inspector_property);
        } else if selected == self.home.hero().inspect_id() {
            self.home
                .hero()
                .render_inspector(frame, area, self.inspector_property);
        } else if selected == ElementId::SECTION_DEMO {
            self.home
                .render_demo_inspector(frame, area, self.inspector_property);
        } else if selected == ElementId::SECTION_EXPLANATION {
            self.home
                .render_explanation_inspector(frame, area, self.inspector_property);
        } else if selected == ElementId::SECTION_CTA {
            self.home
                .render_cta_inspector(frame, area, self.inspector_property);
        } else {
            self.shell
                .render_inspector(frame, area, selected, self.inspector_property);
        }
    }

    fn handle_inspector_key(&mut self, key_event: KeyEvent) {
        if key_event.code == KeyCode::Esc {
            self.selected = None;
            self.inspector_property = 0;
            return;
        }

        if matches!(key_event.code, KeyCode::Char(']') | KeyCode::Down) {
            self.next_inspector_property();
            return;
        }

        if matches!(key_event.code, KeyCode::Char('[') | KeyCode::Up) {
            self.previous_inspector_property();
            return;
        }

        if key_event.code == KeyCode::PageDown {
            self.inspector_offset_y = self.inspector_offset_y.saturating_add(4);
            return;
        }

        if key_event.code == KeyCode::PageUp {
            self.inspector_offset_y = self.inspector_offset_y.saturating_sub(4);
            return;
        }

        let Some(selected) = self.selected else {
            return;
        };

        if selected == self.header_nav.inspect_id() {
            self.header_nav
                .handle_inspector_key(key_event.code, self.inspector_property);
        } else if self.header_nav.button(selected).is_some() {
            self.header_nav
                .handle_inspector_key(key_event.code, self.inspector_property);
        } else if selected == self.home.hero().inspect_id() {
            self.home
                .hero_mut()
                .handle_inspector_key(key_event.code, self.inspector_property);
        } else if selected == ElementId::SECTION_DEMO {
            self.home
                .handle_demo_inspector_key(key_event.code, self.inspector_property);
        } else if selected == ElementId::SECTION_EXPLANATION {
            self.home
                .handle_explanation_inspector_key(key_event.code, self.inspector_property);
        } else if selected == ElementId::SECTION_CTA {
            self.home
                .handle_cta_inspector_key(key_event.code, self.inspector_property);
        } else {
            self.shell
                .handle_inspector_key(selected, key_event.code, self.inspector_property);
        }
    }

    fn next_inspector_property(&mut self) {
        let count = self.selected_property_count();
        if count > 0 {
            self.inspector_property = (self.inspector_property + 1) % count;
        }
    }

    fn previous_inspector_property(&mut self) {
        let count = self.selected_property_count();
        if count > 0 {
            self.inspector_property = (self.inspector_property + count - 1) % count;
        }
    }

    fn selected_property_count(&self) -> usize {
        self.selected.map_or(0, |selected| {
            if selected == self.header_nav.inspect_id() {
                self.header_nav.property_count()
            } else {
                self.header_nav.button(selected).map_or_else(
                    || {
                        if selected == self.home.hero().inspect_id() {
                            self.home.hero().property_count()
                        } else if selected == ElementId::SECTION_DEMO {
                            self.home.demo_property_count()
                        } else if selected == ElementId::SECTION_EXPLANATION {
                            self.home.explanation_property_count()
                        } else if selected == ElementId::SECTION_CTA {
                            self.home.cta_property_count()
                        } else {
                            self.shell.property_count(selected)
                        }
                    },
                    |_| self.header_nav.property_count(),
                )
            }
        })
    }

    fn is_inspectable(&self, id: ElementId) -> bool {
        id == self.header_nav.inspect_id()
            || self.header_nav.button(id).is_some()
            || id == self.home.hero().inspect_id()
            || id == ElementId::SECTION_DEMO
            || id == ElementId::SECTION_EXPLANATION
            || id == ElementId::SECTION_CTA
            || id == ElementId::HEADER
            || id == ElementId::FOOTER
    }

    fn last_body_area_or(&self, fallback: Rect) -> Rect {
        if self.last_body_area.width > 0 && self.last_body_area.height > 0 {
            self.last_body_area
        } else {
            fallback
        }
    }
}

impl Default for SiteApp {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::SiteApp;
    use crate::site::SurfaceId;
    use crate::ui::snapshot::snapshot_frame;
    use crate::ui::input::{ElementId, InputEvent};
    use ratatui::layout::Rect;
    use ratzilla::event::{KeyCode, MouseButton, MouseEvent, MouseEventKind};
    use std::time::Duration;

    #[test]
    fn explanation_node_click_updates_selected_node() {
        let viewport = Rect::new(0, 0, 140, 60);
        let mut site = SiteApp::new();
        assert!(site.configure_explanation_snapshot(viewport, None));

        let mut regions = Vec::new();
        site.collect_interactive_regions(viewport, &mut regions);
        let target = regions
            .iter()
            .find(|region| matches!(region.id, ElementId::PrototypeNode(_)))
            .copied()
            .expect("explanation node region");

        site.handle_input(
            InputEvent::Mouse(MouseEvent {
                button: MouseButton::Left,
                event: MouseEventKind::Pressed,
                x: u32::from(target.rect.x.saturating_add(1)),
                y: u32::from(target.rect.y.saturating_add(1)),
                ctrl: false,
                alt: false,
                shift: false,
            }),
            Some(target.id),
        );

        assert_eq!(site.explanation_selected_node(), Some(0));
    }

    #[test]
    fn body_surface_regions_exist_without_prior_scroll_or_render() {
        let viewport = Rect::new(0, 0, 140, 54);
        let site = SiteApp::new();
        let mut regions = Vec::new();

        site.collect_surface_interactive_regions(SurfaceId::Body, viewport, &mut regions);

        assert!(regions.iter().any(|region| region.id == ElementId::BODY));
        assert!(regions
            .iter()
            .any(|region| region.id == ElementId::SECTION_HERO));
    }

    #[test]
    fn multi_surface_render_survives_scroll_on_small_body_viewport() {
        let mut site = SiteApp::new();
        let body = Rect::new(0, 0, 140, 28);

        snapshot_frame(body.width, body.height, |frame| {
            site.render_surface(SurfaceId::Body, frame, Duration::ZERO);
        })
        .expect("initial body render");

        for _ in 0..6 {
            site.handle_input(
                InputEvent::Key(ratzilla::event::KeyEvent {
                    code: KeyCode::PageDown,
                    ctrl: false,
                    alt: false,
                    shift: false,
                }),
                Some(ElementId::BODY),
            );
        }

        snapshot_frame(body.width, body.height, |frame| {
            site.render_surface(SurfaceId::Body, frame, Duration::ZERO);
        })
        .expect("scrolled body render");

        snapshot_frame(140, 8, |frame| {
            site.render_surface(SurfaceId::Header, frame, Duration::ZERO);
        })
        .expect("header render after scroll");

        snapshot_frame(140, 6, |frame| {
            site.render_surface(SurfaceId::Footer, frame, Duration::ZERO);
        })
        .expect("footer render after scroll");
    }
}
