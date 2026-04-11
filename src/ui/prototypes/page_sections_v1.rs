use std::{cell::Cell, io, time::Duration};

use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Widget, Wrap},
    Frame,
};
use ratzilla::event::{KeyCode, MouseEventKind};

use crate::ui::{
    chrome::{colors, outer_shell_block},
    contracts::Prototype,
    input::{ElementId, InputEvent, InteractiveRegion},
};

const SECTIONS: [SectionSpec; 6] = [
    SectionSpec {
        id: "hero",
        eyebrow: "01 / hero landing",
        title: "First screen: explain why Ploke exists.",
        role: "Immediate hook. One product promise. One proof cue. No dense panels yet.",
    },
    SectionSpec {
        id: "demo",
        eyebrow: "02 / product demo",
        title: "Show the collaboration loop in motion.",
        role: "A short terminal-native interaction: ask, resolve code graph, answer with evidence.",
    },
    SectionSpec {
        id: "explanation",
        eyebrow: "03 / explanation",
        title: "Make the code graph idea concrete.",
        role: "Explain native Rust parsing, structural context, and why raw file stuffing is weaker.",
    },
    SectionSpec {
        id: "evals",
        eyebrow: "04 / evals",
        title: "Put the proof where the reader can audit it.",
        role: "Success/failure bars, selected instances, model/provider/batch labels, and links to details.",
    },
    SectionSpec {
        id: "cta",
        eyebrow: "05 / call to action",
        title: "Route the reader without interrupting the story.",
        role: "GitHub for open source users, Blog for technical depth, Contact for commercial license.",
    },
    SectionSpec {
        id: "more-info",
        eyebrow: "06 / more info",
        title: "Leave room for supporting material.",
        role: "Licensing, architecture notes, benchmarks, FAQ, or investor-facing context.",
    },
];

pub struct PageSectionsV1 {
    scroll: Cell<u16>,
    inspector: InspectorState,
    header_nav: HeaderNav,
}

impl PageSectionsV1 {
    pub fn new() -> Self {
        Self {
            scroll: Cell::new(0),
            inspector: InspectorState::new(),
            header_nav: HeaderNav::new(),
        }
    }
}

impl Prototype for PageSectionsV1 {
    fn name(&self) -> &'static str {
        "page_sections_v1"
    }

    fn render(&self, frame: &mut Frame, _elapsed: Duration) {
        let viewport = frame.area();
        frame.render_widget(
            Block::new().style(Style::default().bg(colors::BG)),
            viewport,
        );

        let outer = outer_shell_block();
        let inner = outer.inner(viewport);
        frame.render_widget(outer, viewport);

        let layout = PageLayout::new(inner);
        let slide_height = slide_height(layout.body);
        let max_scroll = max_scroll(layout.body, slide_height);
        let scroll = self.scroll.get().min(max_scroll);
        self.scroll.set(scroll);

        render_header(
            frame,
            layout.header,
            active_section_index(scroll, slide_height),
            &self.header_nav,
            self.inspector.selected.get(),
        );
        render_scrolled_sections(frame, layout.body, scroll, slide_height);
        render_footer(frame, layout.footer, scroll, max_scroll);
        render_inspector_panel(frame, inner, &self.inspector, &self.header_nav);
    }

    fn render_pane(
        &self,
        frame: &mut Frame,
        full_viewport: Rect,
        pane_id: &str,
        _elapsed: Duration,
    ) -> io::Result<()> {
        let area = frame.area();
        frame.render_widget(Block::new().style(Style::default().bg(colors::BG)), area);

        match pane_id {
            "header" => render_header(frame, area, 0, &self.header_nav, None),
            "body" => render_scrolled_sections(frame, area, 0, slide_height(area)),
            "footer" => render_footer(frame, area, 0, 0),
            id => {
                let index = section_index(id).ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "unknown pane id: expected header, body, footer, hero, demo, explanation, evals, cta, more-info",
                    )
                })?;
                render_section(frame.buffer_mut(), area, index);
            }
        }

        let _ = full_viewport;
        Ok(())
    }

    fn pane_rect(&self, full_viewport: Rect, pane_id: &str) -> Option<Rect> {
        let layout = PageLayout::new(outer_shell_block().inner(full_viewport));
        match pane_id {
            "header" => Some(layout.header),
            "body" => Some(layout.body),
            "footer" => Some(layout.footer),
            id if section_index(id).is_some() => Some(layout.body),
            _ => None,
        }
    }

    fn collect_interactive_regions(&self, viewport: Rect, out: &mut Vec<InteractiveRegion>) {
        let layout = PageLayout::new(outer_shell_block().inner(viewport));
        out.push(
            InteractiveRegion::new(ElementId::BODY, layout.body)
                .focusable()
                .scrollable()
                .primary(),
        );
        self.header_nav
            .collect_interactive_regions(layout.header, out);
        out.push(InteractiveRegion::new(ElementId::HEADER, layout.header));
        out.push(InteractiveRegion::new(ElementId::FOOTER, layout.footer));
    }

    fn handle_input(&self, event: InputEvent, target: Option<ElementId>) {
        match event {
            InputEvent::Key(key_event)
                if target.is_some_and(|id| self.header_nav.button(id).is_some()) =>
            {
                if key_event.code == KeyCode::Esc {
                    self.inspector.selected.set(None);
                } else if let Some(id) =
                    target.filter(|id| self.inspector.selected.get() == Some(*id))
                {
                    self.header_nav.handle_inspector_key(id, key_event.code);
                }
            }
            InputEvent::Key(key_event) if target == Some(ElementId::BODY) => {
                let next = match key_event.code {
                    KeyCode::Down | KeyCode::Char('j') => self.scroll.get().saturating_add(3),
                    KeyCode::Up | KeyCode::Char('k') => self.scroll.get().saturating_sub(3),
                    KeyCode::PageDown | KeyCode::Char(' ') => self.scroll.get().saturating_add(18),
                    KeyCode::PageUp => self.scroll.get().saturating_sub(18),
                    KeyCode::Home | KeyCode::Char('g') => 0,
                    KeyCode::End | KeyCode::Char('G') => u16::MAX,
                    _ => self.scroll.get(),
                };
                self.scroll.set(next);
            }
            InputEvent::Mouse(mouse_event)
                if target.is_some_and(|id| self.header_nav.button(id).is_some())
                    && mouse_event.event == MouseEventKind::Pressed =>
            {
                self.inspector.selected.set(target);
            }
            InputEvent::Mouse(mouse_event)
                if mouse_event.event == MouseEventKind::Pressed
                    && !target.is_some_and(|id| self.header_nav.button(id).is_some()) =>
            {
                self.inspector.selected.set(None);
            }
            InputEvent::Wheel(wheel_event) if target == Some(ElementId::BODY) => {
                let step = wheel_step(wheel_event.delta_y.abs());
                let next = if wheel_event.delta_y > 0.0 {
                    self.scroll.get().saturating_add(step)
                } else if wheel_event.delta_y < 0.0 {
                    self.scroll.get().saturating_sub(step)
                } else {
                    self.scroll.get()
                };
                self.scroll.set(next);
            }
            _ => {}
        }
    }
}

struct PageLayout {
    header: Rect,
    body: Rect,
    footer: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(12),
                Constraint::Length(3),
            ])
            .split(inner);

        Self {
            header: vertical[0],
            body: vertical[1],
            footer: vertical[2],
        }
    }
}

#[derive(Clone, Copy)]
struct SectionSpec {
    id: &'static str,
    eyebrow: &'static str,
    title: &'static str,
    role: &'static str,
}

const DEFAULT_NAV_PADDING: u16 = 1;

#[derive(Default)]
struct InspectorState {
    selected: Cell<Option<ElementId>>,
}

impl InspectorState {
    fn new() -> Self {
        Self {
            selected: Cell::new(None),
        }
    }
}

trait InspectableElement {
    fn inspect_id(&self) -> ElementId;
    fn inspect_label(&self) -> &'static str;
    fn render_inspector(&self, frame: &mut Frame, area: Rect);
    fn handle_inspector_key(&self, key: KeyCode);
}

struct HeaderNav {
    buttons: [HeaderButton; 6],
}

impl HeaderNav {
    fn new() -> Self {
        Self {
            buttons: [
                HeaderButton::new(ElementId::NAV_PRODUCT, "Product", NavActivation::Product),
                HeaderButton::new(ElementId::NAV_DEMO, "Demo", NavActivation::Section("demo")),
                HeaderButton::new(
                    ElementId::NAV_EVALS,
                    "Evals",
                    NavActivation::Section("evals"),
                ),
                HeaderButton::new(ElementId::NAV_GITHUB, "GitHub", NavActivation::Never),
                HeaderButton::new(
                    ElementId::NAV_LICENSE,
                    "License",
                    NavActivation::Section("cta"),
                ),
                HeaderButton::new(
                    ElementId::NAV_CONTACT,
                    "Contact",
                    NavActivation::Section("cta"),
                ),
            ],
        }
    }

    fn spans(
        &self,
        active_section: &'static str,
        selected: Option<ElementId>,
    ) -> Vec<Span<'static>> {
        let mut spans = Vec::with_capacity(self.buttons.len().saturating_mul(2).saturating_sub(1));
        for (index, button) in self.buttons.iter().enumerate() {
            if index > 0 {
                spans.push(Span::raw(" "));
            }
            spans.push(button.span(
                button.is_active(active_section),
                selected == Some(button.inspect_id()),
            ));
        }
        spans
    }

    fn collect_interactive_regions(&self, area: Rect, out: &mut Vec<InteractiveRegion>) {
        let mut x = area.x;
        for button in &self.buttons {
            let width = button.width();
            out.push(
                InteractiveRegion::new(button.inspect_id(), Rect::new(x, area.y, width, 1))
                    .focusable(),
            );
            x = x.saturating_add(width).saturating_add(1);
        }
    }

    fn button(&self, id: ElementId) -> Option<&HeaderButton> {
        self.buttons.iter().find(|button| button.inspect_id() == id)
    }

    fn handle_inspector_key(&self, id: ElementId, key: KeyCode) {
        if let Some(button) = self.button(id) {
            button.handle_inspector_key(key);
        }
    }
}

struct HeaderButton {
    id: ElementId,
    label: &'static str,
    activation: NavActivation,
    padding_x: Cell<u16>,
}

impl HeaderButton {
    fn new(id: ElementId, label: &'static str, activation: NavActivation) -> Self {
        Self {
            id,
            label,
            activation,
            padding_x: Cell::new(DEFAULT_NAV_PADDING),
        }
    }

    fn width(&self) -> u16 {
        self.label
            .len()
            .saturating_add(self.padding_x.get() as usize * 2)
            .min(u16::MAX as usize) as u16
    }

    fn is_active(&self, active_section: &str) -> bool {
        match self.activation {
            NavActivation::Product => active_section != "evals" && active_section != "cta",
            NavActivation::Section(section) => active_section == section,
            NavActivation::Never => false,
        }
    }

    fn span(&self, active: bool, selected: bool) -> Span<'static> {
        let style = if selected {
            Style::default()
                .fg(colors::BG)
                .bg(colors::TEXT)
                .add_modifier(Modifier::BOLD)
        } else if active {
            Style::default()
                .fg(colors::BG)
                .bg(colors::ACCENT)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(colors::MUTED).bg(colors::PANEL)
        };
        let padding = " ".repeat(self.padding_x.get() as usize);
        Span::styled(format!("{padding}{}{padding}", self.label), style)
    }
}

impl InspectableElement for HeaderButton {
    fn inspect_id(&self) -> ElementId {
        self.id
    }

    fn inspect_label(&self) -> &'static str {
        self.label
    }

    fn render_inspector(&self, frame: &mut Frame, area: Rect) {
        let padding = self.padding_x.get();
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled("id       ", Style::default().fg(colors::MUTED)),
                Span::styled(self.inspect_id().label(), Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::styled("element  ", Style::default().fg(colors::MUTED)),
                Span::styled(self.inspect_label(), Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::styled("property ", Style::default().fg(colors::MUTED)),
                Span::styled("padding_x", Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::styled("value    ", Style::default().fg(colors::MUTED)),
                Span::styled(padding.to_string(), Style::default().fg(colors::ACCENT)),
            ]),
            Line::raw(""),
            Line::from(Span::styled(
                "+/- adjust  r reset  esc close",
                Style::default().fg(colors::MUTED),
            )),
        ]);

        frame.render_widget(
            Paragraph::new(text).block(
                Block::bordered()
                    .title(" Inspector ")
                    .border_style(Style::default().fg(colors::ACCENT))
                    .style(Style::default().bg(colors::PANEL)),
            ),
            area,
        );
    }

    fn handle_inspector_key(&self, key: KeyCode) {
        match key {
            KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Right => {
                self.padding_x.set((self.padding_x.get() + 1).min(8))
            }
            KeyCode::Char('-') | KeyCode::Left => {
                self.padding_x.set(self.padding_x.get().saturating_sub(1))
            }
            KeyCode::Char('r') => self.padding_x.set(DEFAULT_NAV_PADDING),
            _ => {}
        }
    }
}

#[derive(Clone, Copy)]
enum NavActivation {
    Product,
    Section(&'static str),
    Never,
}

fn render_header(
    frame: &mut Frame,
    area: Rect,
    active_index: usize,
    nav: &HeaderNav,
    selected: Option<ElementId>,
) {
    let active = SECTIONS
        .get(active_index)
        .map(|section| section.id)
        .unwrap_or("hero");
    let nav = Line::from(nav.spans(active, selected));

    frame.render_widget(
        Paragraph::new(nav).block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(Style::default().fg(colors::BORDER)),
        ),
        area,
    );
}

fn render_footer(frame: &mut Frame, area: Rect, scroll: u16, max_scroll: u16) {
    let progress = if max_scroll == 0 {
        "top".to_owned()
    } else {
        format!("{:>3}%", (scroll as u32 * 100 / max_scroll as u32).min(100))
    };

    let footer = Line::from(vec![
        Span::styled("Scroll ", Style::default().fg(colors::MUTED)),
        Span::styled(progress, Style::default().fg(colors::TEXT)),
        Span::styled(
            "  |  j/k, wheel, PgUp/PgDn  |  ",
            Style::default().fg(colors::MUTED),
        ),
        Span::styled(
            "GitHub",
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::UNDERLINED),
        ),
        Span::raw("  "),
        Span::styled(
            "Blog",
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::UNDERLINED),
        ),
        Span::raw("  "),
        Span::styled(
            "Contact",
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::UNDERLINED),
        ),
        Span::styled(
            "  GPL-3.0 + Business License",
            Style::default().fg(colors::MUTED),
        ),
    ]);

    frame.render_widget(
        Paragraph::new(footer).alignment(Alignment::Center).block(
            Block::default()
                .borders(Borders::TOP)
                .border_style(Style::default().fg(colors::BORDER)),
        ),
        area,
    );
}

fn render_inspector_panel(
    frame: &mut Frame,
    shell_area: Rect,
    inspector: &InspectorState,
    nav: &HeaderNav,
) {
    let Some(selected) = inspector.selected.get() else {
        return;
    };
    let Some(button) = nav.button(selected) else {
        return;
    };

    let width = shell_area.width.min(42);
    let height = 10.min(shell_area.height);
    let area = Rect::new(
        shell_area.x + shell_area.width.saturating_sub(width),
        shell_area.y,
        width,
        height,
    );

    button.render_inspector(frame, area);
}

fn render_scrolled_sections(frame: &mut Frame, area: Rect, scroll: u16, slide_height: u16) {
    let document_height = document_height(slide_height);
    let mut document = Buffer::empty(Rect::new(0, 0, area.width, document_height));

    for index in 0..SECTIONS.len() {
        let top = index as u16 * slide_height;
        let rect = Rect::new(0, top, area.width, slide_height);
        render_section(&mut document, rect, index);
    }

    blit_scrolled(&document, area, scroll, frame.buffer_mut());
}

fn render_section(buffer: &mut Buffer, area: Rect, index: usize) {
    let Some(section) = SECTIONS.get(index) else {
        return;
    };
    if area.width < 8 || area.height < 6 {
        return;
    }

    let top_margin = area.height.saturating_sub(12) / 2;
    let content = Rect::new(
        area.x.saturating_add(6),
        area.y.saturating_add(top_margin),
        area.width.saturating_sub(12),
        area.height.saturating_sub(top_margin).min(12),
    );

    Paragraph::new(Text::from(vec![
        Line::from(vec![Span::styled(
            section.eyebrow,
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::raw(""),
        Line::from(vec![Span::styled(
            section.title,
            Style::default()
                .fg(colors::TEXT)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::raw(""),
        Line::from(vec![Span::styled(
            section.role,
            Style::default().fg(colors::MUTED),
        )]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("placeholder", Style::default().fg(colors::MUTED)),
            Span::styled(
                "  content intentionally omitted",
                Style::default().fg(colors::TEXT),
            ),
        ]),
    ]))
    .wrap(Wrap { trim: true })
    .render(content, buffer);

    if index + 1 < SECTIONS.len() {
        let y = area.y.saturating_add(area.height.saturating_sub(2));
        let line = "·".repeat(area.width as usize);
        Paragraph::new(Line::from(Span::styled(
            line,
            Style::default().fg(colors::BORDER),
        )))
        .render(Rect::new(area.x, y, area.width, 1), buffer);
    }
}

fn slide_height(area: Rect) -> u16 {
    area.height.max(16)
}

fn document_height(slide_height: u16) -> u16 {
    slide_height.saturating_mul(SECTIONS.len() as u16)
}

fn max_scroll(area: Rect, slide_height: u16) -> u16 {
    document_height(slide_height).saturating_sub(area.height)
}

fn active_section_index(scroll: u16, slide_height: u16) -> usize {
    if slide_height == 0 {
        return 0;
    }
    (scroll / slide_height).min(SECTIONS.len().saturating_sub(1) as u16) as usize
}

fn section_index(id: &str) -> Option<usize> {
    SECTIONS.iter().position(|section| section.id == id)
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
