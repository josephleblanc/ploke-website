use std::time::Duration;

use ratatui::{buffer::Buffer, layout::Rect, Frame};
use ratzilla::event::KeyCode;

use crate::{
    site::components::{
        eval_playback::EvalPlaybackRun,
        hero_landing::HeroLanding,
        section::{
            render_demo_inspector, render_demo_section, render_section, section_index,
            DEMO_COPY_OPTIONS, HOME_SECTIONS,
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
}

impl Default for HomePage {
    fn default() -> Self {
        Self::with_hero_preset(None)
    }
}

impl HomePage {
    pub fn with_hero_preset(preset: Option<&str>) -> Self {
        Self {
            scroll: 0,
            hero: HeroLanding::with_preset(preset),
            eval_playback: EvalPlaybackRun::demo_run(),
            eval_playback_index: 0,
            demo_copy_index: 0,
        }
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect, elapsed: Duration) {
        let slide_height = slide_height(area);
        let max_scroll = max_scroll(area, slide_height);
        self.scroll = self.scroll.min(max_scroll);
        render_scrolled_sections(
            frame,
            area,
            self.scroll,
            slide_height,
            &mut self.hero,
            &self.eval_playback,
            elapsed,
            self.eval_playback_index,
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
                render_scrolled_sections_snapshot(
                    frame,
                    area,
                    0,
                    slide_height(area),
                    &self.hero,
                    &self.eval_playback,
                    elapsed,
                    self.eval_playback_index,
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
                        self.eval_playback_index,
                        index + 1 < HOME_SECTIONS.len(),
                    );
                } else {
                    render_section(
                        frame.buffer_mut(),
                        area,
                        section,
                        index + 1 < HOME_SECTIONS.len(),
                    );
                }
                true
            }
        }
    }

    pub fn active_section(&self, body: Rect) -> &'static str {
        let index = active_section_index(self.scroll, slide_height(body));
        HOME_SECTIONS
            .get(index)
            .map(|section| section.id)
            .unwrap_or("hero")
    }

    pub fn scroll(&self) -> u16 {
        self.scroll
    }

    pub fn max_scroll(&self, body: Rect) -> u16 {
        max_scroll(body, slide_height(body))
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
            _ => {}
        }
    }

    pub fn collect_interactive_regions(
        &self,
        viewport: Rect,
        body: Rect,
        out: &mut Vec<InteractiveRegion>,
    ) {
        if self.active_section(body) == "hero" {
            out.push(InteractiveRegion::new(ElementId::SECTION_HERO, viewport).focusable());
        } else if self.active_section(body) == "demo" {
            out.push(InteractiveRegion::new(ElementId::SECTION_DEMO, viewport).focusable());
        }
    }

    pub fn hero(&self) -> &HeroLanding {
        &self.hero
    }

    pub fn hero_mut(&mut self) -> &mut HeroLanding {
        &mut self.hero
    }

    pub fn demo_property_count(&self) -> usize {
        1
    }

    pub fn render_demo_inspector(&self, frame: &mut Frame, area: Rect, selected_property: usize) {
        render_demo_inspector(frame, area, selected_property, self.demo_copy_index);
    }

    pub fn handle_demo_inspector_key(&mut self, key: KeyCode, selected_property: usize) {
        if selected_property != 0 {
            return;
        }
        match key {
            KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Right => {
                self.demo_copy_index = (self.demo_copy_index + 1) % DEMO_COPY_OPTIONS.len() as u16;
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
        }
    }

    fn advance_eval_playback(&mut self, delta: isize) {
        let total = self.eval_playback.display_len();
        if total == 0 {
            self.eval_playback_index = 0;
            return;
        }
        let current = self.eval_playback_index as isize;
        let next = (current + delta).clamp(0, total.saturating_sub(1) as isize);
        self.eval_playback_index = next as usize;
    }
}

fn render_scrolled_sections(
    frame: &mut Frame,
    area: Rect,
    scroll: u16,
    slide_height: u16,
    hero: &mut HeroLanding,
    eval_playback: &EvalPlaybackRun,
    elapsed: Duration,
    eval_playback_index: usize,
) {
    let document_height = document_height(slide_height);
    let mut document = Buffer::empty(Rect::new(0, 0, area.width, document_height));

    for (index, section) in HOME_SECTIONS.iter().enumerate() {
        let top = index as u16 * slide_height;
        let rect = Rect::new(0, top, area.width, slide_height);
        if section.id == "hero" {
            hero.render(&mut document, rect, elapsed);
        } else if section.id == "demo" {
            render_demo_section(
                &mut document,
                rect,
                *section,
                eval_playback,
                0,
                eval_playback_index,
                index + 1 < HOME_SECTIONS.len(),
            );
        } else {
            render_section(
                &mut document,
                rect,
                *section,
                index + 1 < HOME_SECTIONS.len(),
            );
        }
    }

    blit_scrolled(&document, area, scroll, frame.buffer_mut());
}

fn render_scrolled_sections_snapshot(
    frame: &mut Frame,
    area: Rect,
    scroll: u16,
    slide_height: u16,
    hero: &HeroLanding,
    eval_playback: &EvalPlaybackRun,
    elapsed: Duration,
    eval_playback_index: usize,
) {
    let document_height = document_height(slide_height);
    let mut document = Buffer::empty(Rect::new(0, 0, area.width, document_height));

    for (index, section) in HOME_SECTIONS.iter().enumerate() {
        let top = index as u16 * slide_height;
        let rect = Rect::new(0, top, area.width, slide_height);
        if section.id == "hero" {
            hero.render_snapshot(&mut document, rect, elapsed);
        } else if section.id == "demo" {
            render_demo_section(
                &mut document,
                rect,
                *section,
                eval_playback,
                0,
                eval_playback_index,
                index + 1 < HOME_SECTIONS.len(),
            );
        } else {
            render_section(
                &mut document,
                rect,
                *section,
                index + 1 < HOME_SECTIONS.len(),
            );
        }
    }

    blit_scrolled(&document, area, scroll, frame.buffer_mut());
}

fn slide_height(area: Rect) -> u16 {
    area.height.max(16)
}

fn document_height(slide_height: u16) -> u16 {
    slide_height.saturating_mul(HOME_SECTIONS.len() as u16)
}

fn max_scroll(area: Rect, slide_height: u16) -> u16 {
    document_height(slide_height).saturating_sub(area.height)
}

fn active_section_index(scroll: u16, slide_height: u16) -> usize {
    if slide_height == 0 {
        return 0;
    }
    (scroll / slide_height).min(HOME_SECTIONS.len().saturating_sub(1) as u16) as usize
}

fn wheel_step(delta_y: f32) -> u16 {
    let rows = (delta_y / 32.0).ceil() as u16;
    rows.clamp(1, 8)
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
