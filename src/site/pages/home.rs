use std::time::Duration;

use ratatui::{buffer::Buffer, layout::Rect, Frame};
use ratzilla::event::KeyCode;

use crate::{
    site::components::{
        annotation::ConnectorStyle,
        eval_playback::EvalPlaybackRun,
        explanation_graph::{
            collect_explanation_graph_regions, explanation_node_count, explanation_node_index,
            explanation_property_count, handle_explanation_inspector_key,
            render_explanation_inspector, ExplanationGraphState,
        },
        hero_landing::HeroLanding,
        section::{
            cta_property_count, explanation_graph_area, handle_cta_inspector_key,
            measured_explanation_section_height, render_cta_inspector,
            render_demo_inspector, render_demo_section, render_section, section_index, CtaState,
            DemoNoteTuning, DEMO_CONNECTOR_STYLES, DEMO_COPY_OPTIONS,
            DEMO_NOTE_TUNINGS_DEFAULT, HOME_SECTIONS,
        },
    },
    ui::input::{ElementId, InputEvent, InteractiveRegion},
};

#[derive(Debug)]
pub struct HomePage {
    scroll: u16,
    hero: HeroLanding,
    eval_playback: EvalPlaybackRun,
    eval_playback_index: usize,
    demo_copy_index: u16,
    demo_connector_style_index: u16,
    demo_note_index: u16,
    demo_note_tunings: [DemoNoteTuning; 3],
    explanation_graph: ExplanationGraphState,
    cta: CtaState,
}

impl Default for HomePage {
    fn default() -> Self {
        Self::with_hero_preset(None)
    }
}

impl HomePage {
    pub fn with_hero_preset(preset: Option<&str>) -> Self {
        Self::with_startup_state(preset, None, None)
    }

    pub fn with_startup_state(
        preset: Option<&str>,
        demo_step: Option<usize>,
        demo_connector_style_index: Option<u16>,
    ) -> Self {
        Self {
            scroll: 0,
            hero: HeroLanding::with_preset(preset),
            eval_playback: EvalPlaybackRun::demo_run(),
            eval_playback_index: demo_step.unwrap_or(0),
            demo_copy_index: 0,
            demo_connector_style_index: demo_connector_style_index.unwrap_or(0),
            demo_note_index: 0,
            demo_note_tunings: DEMO_NOTE_TUNINGS_DEFAULT,
            explanation_graph: ExplanationGraphState::default(),
            cta: CtaState::default(),
        }
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect, elapsed: Duration) {
        let sections = section_layout(area);
        let max_scroll = max_scroll(area, &sections);
        self.scroll = self.scroll.min(max_scroll);
        let demo_connector_style = self.demo_connector_style();
        render_scrolled_sections(
            frame,
            area,
            self.scroll,
            &sections,
            &mut self.hero,
            &self.eval_playback,
            elapsed,
            self.demo_copy_index,
            demo_connector_style,
            self.eval_playback_index,
            &self.demo_note_tunings,
            &self.explanation_graph,
            &self.cta,
        );
    }

    pub fn render_pane(
        &self,
        frame: &mut Frame,
        area: Rect,
        pane_id: &str,
        elapsed: Duration,
    ) -> bool {
        match pane_id {
            "body" => {
                let sections = section_layout(area);
                render_scrolled_sections_snapshot(
                    frame,
                    area,
                    0,
                    &sections,
                    &self.hero,
                    &self.eval_playback,
                    elapsed,
                    self.demo_copy_index,
                    self.demo_connector_style(),
                    self.eval_playback_index,
                    &self.demo_note_tunings,
                    &self.explanation_graph,
                    &self.cta,
                );
                true
            }
            id => {
                let Some(index) = section_index(id) else {
                    return false;
                };
                let section = HOME_SECTIONS[index];
                if section.id == "hero" {
                    self.hero.render_snapshot(frame.buffer_mut(), area, elapsed);
                } else if section.id == "demo" {
                    render_demo_section(
                        frame.buffer_mut(),
                        area,
                        section,
                        &self.eval_playback,
                        self.demo_copy_index,
                        self.demo_connector_style(),
                        self.eval_playback_index,
                        &self.demo_note_tunings,
                        index + 1 < HOME_SECTIONS.len(),
                    );
                } else {
                    render_section(
                        frame.buffer_mut(),
                        area,
                        section,
                        index + 1 < HOME_SECTIONS.len(),
                        &self.explanation_graph,
                        &self.cta,
                    );
                }
                true
            }
        }
    }

    pub fn active_section(&self, body: Rect) -> &'static str {
        let sections = section_layout(body);
        let index = active_section_index(self.scroll, body, &sections);
        HOME_SECTIONS
            .get(index)
            .map(|section| section.id)
            .unwrap_or("hero")
    }

    pub fn scroll(&self) -> u16 {
        self.scroll
    }

    pub fn max_scroll(&self, body: Rect) -> u16 {
        max_scroll(body, &section_layout(body))
    }

    pub fn handle_input(&mut self, event: InputEvent, target: Option<ElementId>) {
        match event {
            InputEvent::Key(key_event) if target == Some(ElementId::SECTION_DEMO) => {
                match key_event.code {
                    KeyCode::Right | KeyCode::Char('n') | KeyCode::Char('l') => {
                        self.advance_eval_playback(1);
                    }
                    KeyCode::Left | KeyCode::Char('p') | KeyCode::Char('h') => {
                        self.advance_eval_playback(-1);
                    }
                    _ => {}
                }
            }
            InputEvent::Key(key_event) if target == Some(ElementId::BODY) => {
                let next = match key_event.code {
                    KeyCode::Down | KeyCode::Char('j') => self.scroll.saturating_add(3),
                    KeyCode::Up | KeyCode::Char('k') => self.scroll.saturating_sub(3),
                    KeyCode::PageDown | KeyCode::Char(' ') => self.scroll.saturating_add(18),
                    KeyCode::PageUp => self.scroll.saturating_sub(18),
                    KeyCode::Home | KeyCode::Char('g') => 0,
                    KeyCode::End | KeyCode::Char('G') => u16::MAX,
                    _ => self.scroll,
                };
                self.scroll = next;
            }
            InputEvent::Wheel(wheel_event) if target == Some(ElementId::BODY) => {
                let step = wheel_step(wheel_event.delta_y.abs());
                self.scroll = if wheel_event.delta_y > 0.0 {
                    self.scroll.saturating_add(step)
                } else if wheel_event.delta_y < 0.0 {
                    self.scroll.saturating_sub(step)
                } else {
                    self.scroll
                };
            }
            InputEvent::Mouse(mouse_event) => {
                if let Some(index) = target.and_then(explanation_node_index) {
                    if mouse_event.event == ratzilla::event::MouseEventKind::Pressed {
                        self.explanation_graph.selected_node = Some(index);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn collect_interactive_regions(
        &self,
        _viewport: Rect,
        body: Rect,
        out: &mut Vec<InteractiveRegion>,
    ) {
        let sections = section_layout(body);
        if let Some(hero_rect) = visible_section_rect(body, self.scroll, 0, &sections) {
            out.push(InteractiveRegion::new(ElementId::SECTION_HERO, hero_rect).focusable());
        }
        if let Some(demo_rect) = visible_section_rect(body, self.scroll, 1, &sections) {
            out.push(InteractiveRegion::new(ElementId::SECTION_DEMO, demo_rect).focusable());
        }
        if let Some(explanation_rect) = visible_section_rect(body, self.scroll, 2, &sections) {
            out.push(
                InteractiveRegion::new(ElementId::SECTION_EXPLANATION, explanation_rect)
                    .focusable(),
            );
            if let Some(graph_rect) = explanation_graph_area(explanation_rect) {
                collect_explanation_graph_regions(graph_rect, &self.explanation_graph, out);
            }
        }
        if let Some(cta_rect) = visible_section_rect(body, self.scroll, 4, &sections) {
            out.push(InteractiveRegion::new(ElementId::SECTION_CTA, cta_rect).focusable());
        }
    }

    pub fn hero(&self) -> &HeroLanding {
        &self.hero
    }

    pub fn explanation_selected_node(&self) -> Option<usize> {
        self.explanation_graph.selected_node
    }

    pub fn hero_mut(&mut self) -> &mut HeroLanding {
        &mut self.hero
    }

    pub fn demo_property_count(&self) -> usize {
        8
    }

    pub fn render_demo_inspector(&self, frame: &mut Frame, area: Rect, selected_property: usize) {
        render_demo_inspector(
            frame,
            area,
            selected_property,
            self.demo_copy_index,
            self.demo_connector_style_index,
            self.eval_playback_index,
            self.eval_playback.demo_len(),
            self.demo_note_index,
            self.current_demo_note_tuning(),
        );
    }

    pub fn explanation_property_count(&self) -> usize {
        explanation_property_count()
    }

    pub fn cta_property_count(&self) -> usize {
        cta_property_count()
    }

    pub fn set_explanation_selected_node(&mut self, selected_node: Option<usize>) -> bool {
        match selected_node {
            Some(index) if index < explanation_node_count() => {
                self.explanation_graph.selected_node = Some(index);
                true
            }
            Some(_) => false,
            None => {
                self.explanation_graph.selected_node = None;
                true
            }
        }
    }

    pub fn scroll_to_section(&mut self, section_id: &str, body: Rect) -> bool {
        let Some(index) = section_index(section_id) else {
            return false;
        };
        let sections = section_layout(body);
        self.scroll = sections
            .offsets
            .get(index)
            .copied()
            .unwrap_or(0)
            .min(max_scroll(body, &sections));
        true
    }

    pub fn set_cta_state(
        &mut self,
        layout_variant: Option<u16>,
        copy_variant: Option<u16>,
        footer_variant: Option<u16>,
    ) -> bool {
        if let Some(layout_variant) = layout_variant {
            self.cta.layout_variant = layout_variant;
        }
        if let Some(copy_variant) = copy_variant {
            self.cta.copy_variant = copy_variant;
        }
        if let Some(footer_variant) = footer_variant {
            self.cta.footer_variant = footer_variant;
        }
        true
    }

    pub fn render_explanation_inspector(
        &self,
        frame: &mut Frame,
        area: Rect,
        selected_property: usize,
    ) {
        render_explanation_inspector(frame, area, selected_property, &self.explanation_graph);
    }

    pub fn handle_explanation_inspector_key(&mut self, key: KeyCode, selected_property: usize) {
        handle_explanation_inspector_key(&mut self.explanation_graph, key, selected_property);
    }

    pub fn render_cta_inspector(&self, frame: &mut Frame, area: Rect, selected_property: usize) {
        render_cta_inspector(frame, area, selected_property, &self.cta);
    }

    pub fn handle_cta_inspector_key(&mut self, key: KeyCode, selected_property: usize) {
        handle_cta_inspector_key(&mut self.cta, key, selected_property);
    }

    pub fn handle_demo_inspector_key(&mut self, key: KeyCode, selected_property: usize) {
        match selected_property {
            0 => match key {
                KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Right => {
                    self.demo_copy_index =
                        (self.demo_copy_index + 1) % DEMO_COPY_OPTIONS.len() as u16;
                }
                KeyCode::Char('-') | KeyCode::Left => {
                    self.demo_copy_index = if self.demo_copy_index == 0 {
                        DEMO_COPY_OPTIONS.len() as u16 - 1
                    } else {
                        self.demo_copy_index - 1
                    };
                }
                KeyCode::Char('r') => {
                    self.demo_copy_index = 0;
                }
                _ => {}
            },
            1 => match key {
                KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Right => {
                    self.demo_connector_style_index =
                        (self.demo_connector_style_index + 1) % DEMO_CONNECTOR_STYLES.len() as u16;
                }
                KeyCode::Char('-') | KeyCode::Left => {
                    self.demo_connector_style_index = if self.demo_connector_style_index == 0 {
                        DEMO_CONNECTOR_STYLES.len() as u16 - 1
                    } else {
                        self.demo_connector_style_index - 1
                    };
                }
                KeyCode::Char('r') => {
                    self.demo_connector_style_index = 0;
                }
                _ => {}
            },
            2 => match key {
                KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Right => {
                    self.demo_note_index =
                        (self.demo_note_index + 1) % self.demo_note_tunings.len() as u16;
                }
                KeyCode::Char('-') | KeyCode::Left => {
                    self.demo_note_index = if self.demo_note_index == 0 {
                        self.demo_note_tunings.len() as u16 - 1
                    } else {
                        self.demo_note_index - 1
                    };
                }
                KeyCode::Char('r') => {
                    self.demo_note_index = 0;
                }
                _ => {}
            },
            3 => match key {
                KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Right => {
                    self.current_demo_note_tuning_mut().inset_dx += 1;
                }
                KeyCode::Char('-') | KeyCode::Left => {
                    self.current_demo_note_tuning_mut().inset_dx -= 1;
                }
                KeyCode::Char('r') => {
                    self.current_demo_note_tuning_mut().inset_dx = 0;
                }
                _ => {}
            },
            4 => match key {
                KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Right => {
                    self.current_demo_note_tuning_mut().y_offset += 1;
                }
                KeyCode::Char('-') | KeyCode::Left => {
                    self.current_demo_note_tuning_mut().y_offset -= 1;
                }
                KeyCode::Char('r') => {
                    self.current_demo_note_tuning_mut().y_offset = 0;
                }
                _ => {}
            },
            5 => match key {
                KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Right => {
                    self.current_demo_note_tuning_mut().width_delta += 1;
                }
                KeyCode::Char('-') | KeyCode::Left => {
                    self.current_demo_note_tuning_mut().width_delta -= 1;
                }
                KeyCode::Char('r') => {
                    self.current_demo_note_tuning_mut().width_delta = 0;
                }
                _ => {}
            },
            6 => match key {
                KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Right => {
                    let next = next_route_hint(self.current_demo_note_tuning().hint, 1);
                    self.current_demo_note_tuning_mut().hint = next;
                }
                KeyCode::Char('-') | KeyCode::Left => {
                    let next = next_route_hint(self.current_demo_note_tuning().hint, -1);
                    self.current_demo_note_tuning_mut().hint = next;
                }
                KeyCode::Char('r') => {
                    self.current_demo_note_tuning_mut().hint = DEMO_NOTE_TUNINGS_DEFAULT
                        [self.demo_note_index as usize % self.demo_note_tunings.len()]
                    .hint;
                }
                _ => {}
            },
            7 => match key {
                KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Right => {
                    self.advance_eval_playback(1);
                }
                KeyCode::Char('-') | KeyCode::Left => {
                    self.advance_eval_playback(-1);
                }
                KeyCode::Char('r') => {
                    self.eval_playback_index = 0;
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn advance_eval_playback(&mut self, delta: isize) {
        let total = self.eval_playback.demo_len();
        if total == 0 {
            self.eval_playback_index = 0;
            return;
        }
        let current = self.eval_playback_index as isize;
        let next = (current + delta).clamp(0, total.saturating_sub(1) as isize);
        self.eval_playback_index = next as usize;
    }

    fn demo_connector_style(&self) -> ConnectorStyle {
        DEMO_CONNECTOR_STYLES
            [self.demo_connector_style_index as usize % DEMO_CONNECTOR_STYLES.len()]
    }

    fn current_demo_note_tuning(&self) -> DemoNoteTuning {
        self.demo_note_tunings[self.demo_note_index as usize % self.demo_note_tunings.len()]
    }

    fn current_demo_note_tuning_mut(&mut self) -> &mut DemoNoteTuning {
        let index = self.demo_note_index as usize % self.demo_note_tunings.len();
        &mut self.demo_note_tunings[index]
    }
}

fn render_scrolled_sections(
    frame: &mut Frame,
    area: Rect,
    scroll: u16,
    sections: &SectionLayout,
    hero: &mut HeroLanding,
    eval_playback: &EvalPlaybackRun,
    elapsed: Duration,
    demo_copy_index: u16,
    demo_connector_style: ConnectorStyle,
    eval_playback_index: usize,
    demo_note_tunings: &[DemoNoteTuning],
    explanation_graph: &ExplanationGraphState,
    cta: &CtaState,
) {
    let document_height = document_height(sections);
    let mut document = Buffer::empty(Rect::new(0, 0, area.width, document_height));

    for (index, section) in HOME_SECTIONS.iter().enumerate() {
        let top = sections.offsets.get(index).copied().unwrap_or(0);
        let height = sections.heights.get(index).copied().unwrap_or(0);
        let rect = Rect::new(0, top, area.width, height);
        if section.id == "hero" {
            hero.render(&mut document, rect, elapsed);
        } else if section.id == "demo" {
            render_demo_section(
                &mut document,
                rect,
                *section,
                eval_playback,
                demo_copy_index,
                demo_connector_style,
                eval_playback_index,
                demo_note_tunings,
                index + 1 < HOME_SECTIONS.len(),
            );
        } else {
            render_section(
                &mut document,
                rect,
                *section,
                index + 1 < HOME_SECTIONS.len(),
                explanation_graph,
                cta,
            );
        }
    }

    blit_scrolled(&document, area, scroll, frame.buffer_mut());
}

fn render_scrolled_sections_snapshot(
    frame: &mut Frame,
    area: Rect,
    scroll: u16,
    sections: &SectionLayout,
    hero: &HeroLanding,
    eval_playback: &EvalPlaybackRun,
    elapsed: Duration,
    demo_copy_index: u16,
    demo_connector_style: ConnectorStyle,
    eval_playback_index: usize,
    demo_note_tunings: &[DemoNoteTuning],
    explanation_graph: &ExplanationGraphState,
    cta: &CtaState,
) {
    let document_height = document_height(sections);
    let mut document = Buffer::empty(Rect::new(0, 0, area.width, document_height));

    for (index, section) in HOME_SECTIONS.iter().enumerate() {
        let top = sections.offsets.get(index).copied().unwrap_or(0);
        let height = sections.heights.get(index).copied().unwrap_or(0);
        let rect = Rect::new(0, top, area.width, height);
        if section.id == "hero" {
            hero.render_snapshot(&mut document, rect, elapsed);
        } else if section.id == "demo" {
            render_demo_section(
                &mut document,
                rect,
                *section,
                eval_playback,
                demo_copy_index,
                demo_connector_style,
                eval_playback_index,
                demo_note_tunings,
                index + 1 < HOME_SECTIONS.len(),
            );
        } else {
            render_section(
                &mut document,
                rect,
                *section,
                index + 1 < HOME_SECTIONS.len(),
                explanation_graph,
                cta,
            );
        }
    }

    blit_scrolled(&document, area, scroll, frame.buffer_mut());
}

struct SectionLayout {
    heights: Vec<u16>,
    offsets: Vec<u16>,
    total_height: u16,
}

fn section_layout(area: Rect) -> SectionLayout {
    let base = area.height.max(16);
    let heights = HOME_SECTIONS
        .iter()
        .map(|section| section_height(section.id, area, base))
        .collect::<Vec<_>>();
    let mut total_height = 0u16;
    let mut offsets = Vec::with_capacity(heights.len());
    for height in &heights {
        offsets.push(total_height);
        total_height = total_height.saturating_add(*height);
    }
    SectionLayout {
        heights,
        offsets,
        total_height,
    }
}

fn section_height(section_id: &str, area: Rect, base: u16) -> u16 {
    fn clamp_section_height(value: u16, min: u16, base: u16) -> u16 {
        if base <= min {
            base
        } else {
            value.clamp(min, base)
        }
    }

    match section_id {
        "hero" => base,
        "demo" => clamp_section_height(base.saturating_sub(base / 4), 30, base),
        "explanation" => measured_explanation_section_height(area),
        "evals" => base,
        "cta" => clamp_section_height((base / 3).saturating_add(12), 22, base),
        _ => base,
    }
}

fn document_height(sections: &SectionLayout) -> u16 {
    sections.total_height
}

fn max_scroll(area: Rect, sections: &SectionLayout) -> u16 {
    document_height(sections).saturating_sub(area.height)
}

fn active_section_index(scroll: u16, viewport: Rect, sections: &SectionLayout) -> usize {
    if viewport.height == 0 {
        return 0;
    }
    let mut best_index = 0usize;
    let mut best_overlap = 0u16;

    for index in 0..HOME_SECTIONS.len() {
        if let Some(rect) = visible_section_rect(viewport, scroll, index, sections) {
            if rect.height > best_overlap {
                best_overlap = rect.height;
                best_index = index;
            }
        }
    }

    best_index
}

fn wheel_step(delta_y: f32) -> u16 {
    let rows = (delta_y / 32.0).ceil() as u16;
    rows.clamp(1, 8)
}

fn next_route_hint(
    current: crate::site::components::annotation::RouteHint,
    delta: isize,
) -> crate::site::components::annotation::RouteHint {
    use crate::site::components::annotation::RouteHint;
    const HINTS: [RouteHint; 5] = [
        RouteHint::Auto,
        RouteHint::HorizontalFirst,
        RouteHint::VerticalFirst,
        RouteHint::Above,
        RouteHint::Below,
    ];
    let current_index = HINTS.iter().position(|hint| *hint == current).unwrap_or(0) as isize;
    let len = HINTS.len() as isize;
    let next = (current_index + delta).rem_euclid(len) as usize;
    HINTS[next]
}

fn blit_scrolled(document: &Buffer, viewport: Rect, scroll: u16, target: &mut Buffer) {
    for y in 0..viewport.height {
        let source_y = y.saturating_add(scroll);
        if source_y >= document.area.height {
            break;
        }

        for x in 0..viewport.width {
            let source = document[(x, source_y)].clone();
            target[(viewport.x + x, viewport.y + y)] = source;
        }
    }
}

fn visible_section_rect(
    viewport: Rect,
    scroll: u16,
    index: usize,
    sections: &SectionLayout,
) -> Option<Rect> {
    let section_top = sections.offsets.get(index).copied()? as i32 - scroll as i32;
    let section_height = sections.heights.get(index).copied()? as i32;
    let section_bottom = section_top + section_height;
    let viewport_top = 0i32;
    let viewport_bottom = viewport.height as i32;

    let visible_top = section_top.max(viewport_top);
    let visible_bottom = section_bottom.min(viewport_bottom);
    if visible_bottom <= visible_top {
        return None;
    }

    Some(Rect::new(
        viewport.x,
        viewport.y.saturating_add(visible_top as u16),
        viewport.width,
        (visible_bottom - visible_top) as u16,
    ))
}

#[cfg(test)]
mod tests {
    use super::{active_section_index, section_layout, visible_section_rect};
    use ratatui::layout::Rect;

    #[test]
    fn active_section_prefers_largest_visible_overlap() {
        let viewport = Rect::new(0, 0, 120, 40);
        let sections = section_layout(viewport);

        assert_eq!(active_section_index(0, viewport, &sections), 0);
        assert_eq!(active_section_index(39, viewport, &sections), 1);
        assert_eq!(active_section_index(40, viewport, &sections), 1);
    }

    #[test]
    fn visible_section_rect_clips_to_viewport() {
        let viewport = Rect::new(10, 5, 120, 40);
        let sections = section_layout(viewport);

        let hero = visible_section_rect(viewport, 10, 0, &sections).expect("hero visible");
        let demo = visible_section_rect(viewport, 10, 1, &sections).expect("demo visible");

        assert_eq!(hero.y, 5);
        assert_eq!(hero.height, 30);
        assert_eq!(demo.y, 35);
        assert_eq!(demo.height, 10);
    }
}
