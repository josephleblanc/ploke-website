use std::{
    array,
    cell::{Cell, RefCell},
    io,
    time::Duration,
};

use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Widget, Wrap},
    Frame,
};
use ratzilla::event::{KeyCode, MouseEventKind};
use serde::Deserialize;
use tachyonfx::{
    fx, Duration as FxDuration, Effect, EffectRenderer, EffectTimer, Interpolation, Motion,
};

use crate::ui::{
    chrome::{colors, nav_chip, outer_shell_block, panel_block},
    contracts::{Pane, Prototype, RenderContext, TimedPane},
    input::{ElementId, InputEvent, InteractiveRegion},
};

const HERO_JSON: &str = include_str!("../../../data/evals/derived/hero.json");
const STUDY_COUNT: usize = 12;
const SUMMARY_HEIGHT: u16 = 7;
const SECTION_GAP: u16 = 1;
const MIN_CARD_WIDTH: u16 = 44;

pub struct BarChartStudiesV1 {
    hero: HeroSnapshot,
    scroll: Cell<u16>,
    header: HeaderPane,
    studies: StudiesPane,
    footer: FooterPane,
    runtimes: [StudyRuntime; STUDY_COUNT],
}

impl BarChartStudiesV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            scroll: Cell::new(0),
            header: HeaderPane,
            studies: StudiesPane,
            footer: FooterPane,
            runtimes: array::from_fn(|_| StudyRuntime::default()),
        }
    }
}

impl Prototype for BarChartStudiesV1 {
    fn name(&self) -> &'static str {
        "bar_chart_studies_v1"
    }

    fn render(&self, frame: &mut Frame, elapsed: Duration) {
        let viewport = frame.area();
        frame.render_widget(
            Block::new().style(Style::default().bg(colors::BG)),
            viewport,
        );

        let outer = outer_shell_block();
        let inner = outer.inner(viewport);
        frame.render_widget(outer, viewport);

        let layout = PageLayout::new(inner);
        let max_scroll = self.studies.max_scroll(layout.studies, &self.hero);
        let scroll = self.scroll.get().min(max_scroll);
        self.scroll.set(scroll);

        let ctx = RenderContext {
            data: &self.hero,
            elapsed,
        };

        self.header
            .render_timed(frame, layout.header, &ctx, elapsed);
        self.studies
            .render_scrolled(frame, layout.studies, &ctx, scroll, &self.runtimes);
        self.footer
            .render_timed(frame, layout.footer, &ctx, elapsed);
    }

    fn render_pane(
        &self,
        frame: &mut Frame,
        full_viewport: Rect,
        pane_id: &str,
        elapsed: Duration,
    ) -> io::Result<()> {
        let area = frame.area();
        frame.render_widget(Block::new().style(Style::default().bg(colors::BG)), area);

        let full_layout = PageLayout::new(outer_shell_block().inner(full_viewport));
        let ctx = RenderContext {
            data: &self.hero,
            elapsed,
        };

        match pane_id {
            "header" => self.header.render_timed(frame, area, &ctx, elapsed),
            "studies" => {
                let max_scroll = self.studies.max_scroll(full_layout.studies, &self.hero);
                let scroll = self.scroll.get().min(max_scroll);
                self.studies
                    .render_scrolled(frame, area, &ctx, scroll, &self.runtimes);
            }
            "footer" => self.footer.render_timed(frame, area, &ctx, elapsed),
            _ if study_index_by_id(pane_id).is_some() => {
                self.studies
                    .render_study_preview(frame, area, pane_id, &ctx, &self.runtimes)?
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown pane id: expected header, studies, footer, or a study card id",
                ))
            }
        }

        Ok(())
    }

    fn pane_rect(&self, full_viewport: Rect, pane_id: &str) -> Option<Rect> {
        if let Some(index) = study_index_by_id(pane_id) {
            let layout = PageLayout::new(outer_shell_block().inner(full_viewport));
            let studies_inner = panel_block("Bar Chart Studies").inner(layout.studies);
            return Some(StudyLayout::new(studies_inner.width).cards[index]);
        }
        let layout = PageLayout::new(outer_shell_block().inner(full_viewport));
        layout.pane_rect(pane_id)
    }

    fn collect_interactive_regions(&self, viewport: Rect, out: &mut Vec<InteractiveRegion>) {
        let layout = PageLayout::new(outer_shell_block().inner(viewport));
        let scroll = self
            .scroll
            .get()
            .min(self.studies.max_scroll(layout.studies, &self.hero));

        self.studies
            .push_visible_card_regions(layout.studies, &self.hero, scroll, out);

        out.push(
            InteractiveRegion::new(ElementId::STUDIES, layout.studies)
                .focusable()
                .scrollable()
                .primary(),
        );
        out.push(InteractiveRegion::new(ElementId::HEADER, layout.header));
        out.push(InteractiveRegion::new(ElementId::FOOTER, layout.footer));
    }

    fn handle_input(&self, event: InputEvent, target: Option<ElementId>) {
        match event {
            InputEvent::Key(key_event) if target == Some(ElementId::STUDIES) => {
                let next = match key_event.code {
                    KeyCode::Down | KeyCode::Char('j') => self.scroll.get().saturating_add(2),
                    KeyCode::Up | KeyCode::Char('k') => self.scroll.get().saturating_sub(2),
                    KeyCode::PageDown | KeyCode::Char(' ') => self.scroll.get().saturating_add(10),
                    KeyCode::PageUp => self.scroll.get().saturating_sub(10),
                    KeyCode::Home | KeyCode::Char('g') => 0,
                    KeyCode::End | KeyCode::Char('G') => u16::MAX,
                    _ => self.scroll.get(),
                };
                self.scroll.set(next);
            }
            InputEvent::Wheel(wheel_event) if target == Some(ElementId::STUDIES) => {
                let next = if wheel_event.delta_y > 0.0 {
                    self.scroll
                        .get()
                        .saturating_add(wheel_step(wheel_event.delta_y))
                } else if wheel_event.delta_y < 0.0 {
                    self.scroll
                        .get()
                        .saturating_sub(wheel_step(-wheel_event.delta_y))
                } else {
                    self.scroll.get()
                };
                self.scroll.set(next);
            }
            InputEvent::Mouse(mouse_event) => {
                if mouse_event.event != MouseEventKind::Pressed {
                    return;
                }

                if let Some(index) = target.and_then(study_card_index) {
                    self.runtimes[index].replay_requested.set(true);
                    self.runtimes[index].started_ms.set(None);
                    self.runtimes[index].last_effect_ms.set(None);
                    if STUDIES[index].kind == StudyKind::AnimatedSweepOverlay {
                        self.runtimes[index]
                            .effect
                            .replace(Some(new_tachyon_sweep_effect()));
                    }
                }
            }
            _ => {}
        }
    }
}

struct PageLayout {
    header: Rect,
    studies: Rect,
    footer: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(20),
                Constraint::Length(3),
            ])
            .split(inner);

        Self {
            header: vertical[0],
            studies: vertical[1],
            footer: vertical[2],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "studies" => Some(self.studies),
            "footer" => Some(self.footer),
            _ => None,
        }
    }
}

struct HeaderPane;

impl Pane<HeroSnapshot> for HeaderPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let nav = Line::from(vec![
            nav_chip("Chart Studies", true),
            Span::raw(" "),
            nav_chip("Blog", false),
            Span::raw(" "),
            nav_chip("GitHub", false),
            Span::raw(" "),
            nav_chip("License", false),
            Span::raw(" "),
            nav_chip("Contact", false),
        ]);

        frame.render_widget(
            Paragraph::new(nav).block(
                Block::default()
                    .borders(Borders::BOTTOM)
                    .border_style(Style::default().fg(colors::BORDER)),
            ),
            area,
        );
    }
}

impl TimedPane<HeroSnapshot> for HeaderPane {}

struct StudiesPane;

impl StudiesPane {
    fn render_study_preview(
        &self,
        frame: &mut Frame,
        area: Rect,
        pane_id: &str,
        ctx: &RenderContext<'_, HeroSnapshot>,
        runtimes: &[StudyRuntime; STUDY_COUNT],
    ) -> io::Result<()> {
        let index = study_index_by_id(pane_id)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "unknown study card id"))?;
        let card = &STUDIES[index];
        let progress = animation_progress(card, &runtimes[index], ctx.elapsed);
        frame.render_widget(Block::new().style(Style::default().bg(colors::BG)), area);
        render_study_card(frame.buffer_mut(), area, card, ctx.data, progress);
        if card.kind == StudyKind::AnimatedSweepOverlay {
            let now_ms = elapsed_ms(ctx.elapsed);
            let mut effect_ref = runtimes[index].effect.borrow_mut();
            if let Some(effect) = effect_ref.as_mut() {
                let delta_ms = runtimes[index]
                    .last_effect_ms
                    .get()
                    .map(|last| now_ms.saturating_sub(last).max(16))
                    .unwrap_or(40);
                runtimes[index].last_effect_ms.set(Some(now_ms));
                frame.render_effect(effect, area, FxDuration::from_millis(delta_ms));
            }
        }
        Ok(())
    }

    fn render_scrolled(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        scroll: u16,
        runtimes: &[StudyRuntime; STUDY_COUNT],
    ) {
        let block = panel_block("Bar Chart Studies");
        let inner = block.inner(area);
        frame.render_widget(block, area);
        if inner.width < 4 || inner.height < 4 {
            return;
        }

        let study_layout = StudyLayout::new(inner.width);
        let mut document =
            Buffer::empty(Rect::new(0, 0, inner.width, study_layout.document_height));
        self.render_document(&mut document, &study_layout, ctx, runtimes);
        blit_scrolled(&document, inner, scroll, frame.buffer_mut());
        self.render_effects(frame, inner, scroll, ctx.elapsed, &study_layout, runtimes);
    }

    fn render_document(
        &self,
        document: &mut Buffer,
        layout: &StudyLayout,
        ctx: &RenderContext<'_, HeroSnapshot>,
        runtimes: &[StudyRuntime; STUDY_COUNT],
    ) {
        render_summary(document, layout.summary, ctx.data);

        for (index, card) in STUDIES.iter().enumerate() {
            let progress = animation_progress(card, &runtimes[index], ctx.elapsed);
            render_study_card(document, layout.cards[index], card, ctx.data, progress);
        }
    }

    fn max_scroll(&self, area: Rect, _data: &HeroSnapshot) -> u16 {
        let inner_height = area.height.saturating_sub(2);
        StudyLayout::new(area.width.saturating_sub(2))
            .document_height
            .saturating_sub(inner_height)
    }

    fn push_visible_card_regions(
        &self,
        area: Rect,
        _data: &HeroSnapshot,
        scroll: u16,
        out: &mut Vec<InteractiveRegion>,
    ) {
        let inner = panel_block("Bar Chart Studies").inner(area);
        let layout = StudyLayout::new(inner.width);

        for (index, card) in STUDIES.iter().enumerate() {
            if !card.animated {
                continue;
            }
            if let Some(rect) = visible_rect(layout.cards[index], inner, scroll) {
                out.push(InteractiveRegion::new(
                    ElementId::study_card(index as u8),
                    rect,
                ));
            }
        }
    }

    fn render_effects(
        &self,
        frame: &mut Frame,
        viewport: Rect,
        scroll: u16,
        elapsed: Duration,
        layout: &StudyLayout,
        runtimes: &[StudyRuntime; STUDY_COUNT],
    ) {
        let now_ms = elapsed_ms(elapsed);
        for (index, card) in STUDIES.iter().enumerate() {
            if card.kind != StudyKind::AnimatedSweepOverlay {
                continue;
            }
            let Some(screen_rect) = visible_rect(layout.cards[index], viewport, scroll) else {
                continue;
            };

            let mut effect_ref = runtimes[index].effect.borrow_mut();
            let Some(effect) = effect_ref.as_mut() else {
                continue;
            };

            let delta_ms = runtimes[index]
                .last_effect_ms
                .get()
                .map(|last| now_ms.saturating_sub(last).max(16))
                .unwrap_or(40);
            runtimes[index].last_effect_ms.set(Some(now_ms));
            frame.render_effect(effect, screen_rect, FxDuration::from_millis(delta_ms));
        }
    }
}

impl Pane<HeroSnapshot> for StudiesPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_scrolled(
            frame,
            area,
            ctx,
            0,
            &array::from_fn(|_| StudyRuntime::default()),
        );
    }
}

impl TimedPane<HeroSnapshot> for StudiesPane {}

struct FooterPane;

impl Pane<HeroSnapshot> for FooterPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let footer = Line::from(vec![
            Span::styled("Scroll:", Style::default().fg(colors::MUTED)),
            Span::raw(" "),
            Span::styled("j/k", Style::default().fg(colors::ACCENT)),
            Span::raw(" "),
            Span::styled("arrows", Style::default().fg(colors::ACCENT)),
            Span::raw(" "),
            Span::styled("pgup/pgdn", Style::default().fg(colors::ACCENT)),
            Span::raw(" "),
            Span::styled("wheel", Style::default().fg(colors::ACCENT)),
            Span::raw("   "),
            Span::styled("Replay:", Style::default().fg(colors::MUTED)),
            Span::raw(" "),
            Span::styled("click animated cards", Style::default().fg(colors::TEXT)),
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
}

impl TimedPane<HeroSnapshot> for FooterPane {}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StudyKind {
    SolidRatio,
    SplitLine,
    TickRail,
    CapsuleRail,
    CountFirst,
    Ladder,
    RunTape,
    VerticalColumns,
    AnimatedSweepMeter,
    AnimatedRiseColumns,
    AnimatedCascadeLadder,
    AnimatedSweepOverlay,
}

#[derive(Clone, Copy)]
struct StudyCard {
    id: &'static str,
    title: &'static str,
    subtitle: &'static str,
    note: &'static str,
    kind: StudyKind,
    height: u16,
    animated: bool,
    duration_ms: u32,
}

const STUDIES: [StudyCard; STUDY_COUNT] = [
    StudyCard {
        id: "solid-ratio",
        title: "01  Solid ratio bar",
        subtitle: "Baseline treatment. Clear and blunt.",
        note: "Good default when the proof line must read instantly.",
        kind: StudyKind::SolidRatio,
        height: 6,
        animated: false,
        duration_ms: 0,
    },
    StudyCard {
        id: "split-line",
        title: "02  Split-line ratio bar",
        subtitle: "Break labels onto a separate line.",
        note: "Useful when the counts need more air at narrower widths.",
        kind: StudyKind::SplitLine,
        height: 7,
        animated: false,
        duration_ms: 0,
    },
    StudyCard {
        id: "tick-rail",
        title: "03  Thin tick rail",
        subtitle: "Low-weight instrumentation bar.",
        note: "Reads like telemetry instead of a dashboard billboard.",
        kind: StudyKind::TickRail,
        height: 6,
        animated: false,
        duration_ms: 0,
    },
    StudyCard {
        id: "capsule-rail",
        title: "04  Dense capsule rail",
        subtitle: "Chunkier but still restrained.",
        note: "A stronger pulse without taking over the pane.",
        kind: StudyKind::CapsuleRail,
        height: 6,
        animated: false,
        duration_ms: 0,
    },
    StudyCard {
        id: "count-first",
        title: "05  Count-first meter",
        subtitle: "Put the proof number first and the chart second.",
        note: "Strong for investors and non-technical visitors.",
        kind: StudyKind::CountFirst,
        height: 7,
        animated: false,
        duration_ms: 0,
    },
    StudyCard {
        id: "ladder",
        title: "06  Ladder comparison",
        subtitle: "Separate pass and fail into parallel tracks.",
        note: "Useful when the ratio should feel comparative, not blended.",
        kind: StudyKind::Ladder,
        height: 7,
        animated: false,
        duration_ms: 0,
    },
    StudyCard {
        id: "run-tape",
        title: "07  Run tape",
        subtitle: "Per-instance tape with immediate case-level texture.",
        note: "Implies a real sequence of runs rather than a synthetic KPI.",
        kind: StudyKind::RunTape,
        height: 7,
        animated: false,
        duration_ms: 0,
    },
    StudyCard {
        id: "columns",
        title: "08  Vertical signal columns",
        subtitle: "Most terminal-native static treatment in the set.",
        note: "Expressive, but it asks more from the reader.",
        kind: StudyKind::VerticalColumns,
        height: 9,
        animated: false,
        duration_ms: 0,
    },
    StudyCard {
        id: "animated-sweep",
        title: "09  Animated sweep meter",
        subtitle: "Reveals left-to-right when it enters view.",
        note: "Click the card to replay the sweep.",
        kind: StudyKind::AnimatedSweepMeter,
        height: 7,
        animated: true,
        duration_ms: 900,
    },
    StudyCard {
        id: "animated-rise",
        title: "10  Animated rise columns",
        subtitle: "Columns grow upward with a slight phase offset.",
        note: "Feels more alive without becoming flashy.",
        kind: StudyKind::AnimatedRiseColumns,
        height: 10,
        animated: true,
        duration_ms: 1100,
    },
    StudyCard {
        id: "animated-cascade",
        title: "11  Animated cascade ladder",
        subtitle: "Two tracks fill in staggered sequence.",
        note: "The delay between rows helps the comparison land.",
        kind: StudyKind::AnimatedCascadeLadder,
        height: 11,
        animated: true,
        duration_ms: 1200,
    },
    StudyCard {
        id: "animated-overlay",
        title: "12  Sweep overlay band",
        subtitle: "A sweep-over proof band with deterministic stepped reveal.",
        note: "A good stand-in for a future shader/effects pass without giving up snapshot determinism.",
        kind: StudyKind::AnimatedSweepOverlay,
        height: 8,
        animated: true,
        duration_ms: 900,
    },
];

#[derive(Default)]
struct StudyRuntime {
    started_ms: Cell<Option<u32>>,
    replay_requested: Cell<bool>,
    last_effect_ms: Cell<Option<u32>>,
    effect: RefCell<Option<Effect>>,
}

struct StudyLayout {
    summary: Rect,
    cards: [Rect; STUDY_COUNT],
    document_height: u16,
}

impl StudyLayout {
    fn new(width: u16) -> Self {
        let doc_width = width.max(MIN_CARD_WIDTH);
        let summary = Rect::new(0, 0, doc_width, SUMMARY_HEIGHT);
        let mut next_y = summary.height + SECTION_GAP;
        let cards = array::from_fn(|index| {
            let rect = Rect::new(0, next_y, doc_width, STUDIES[index].height);
            next_y = next_y.saturating_add(STUDIES[index].height + SECTION_GAP);
            rect
        });

        Self {
            summary,
            cards,
            document_height: next_y,
        }
    }
}

fn render_summary(document: &mut Buffer, area: Rect, data: &HeroSnapshot) {
    let summary = panel_block("Study Notes");
    let inner = summary.inner(area);
    summary.render(area, document);

    let lines = vec![
        title_line("Bar chart language playground"),
        muted_line("Static and animated proof treatments for the Ploke site prototype."),
        stat_pair_line(
            "Eval batch",
            &data.batch_id,
            "Model",
            &format!("{}/{}", data.selected_provider, data.selected_model),
        ),
        stat_pair_line(
            "Solved",
            &data.instances_succeeded.to_string(),
            "Failed",
            &data.instances_failed.to_string(),
        ),
        stat_pair_line(
            "Success",
            &format!("{:.1}%", data.success_rate() * 100.0),
            "Interaction",
            "wheel scroll + click replay",
        ),
    ];
    Paragraph::new(Text::from(lines))
        .wrap(Wrap { trim: false })
        .render(inner, document);
}

fn render_study_card(
    document: &mut Buffer,
    area: Rect,
    card: &StudyCard,
    data: &HeroSnapshot,
    progress: f32,
) {
    let block = panel_block(card.title);
    let inner = block.inner(area);
    block.render(area, document);
    if inner.width < 4 || inner.height < 3 {
        return;
    }

    let success = data.instances_succeeded;
    let failure = data.instances_failed;
    let total = data.instances_total;
    let width = inner_chart_width(inner.width, 0, 18);
    let lines = match card.kind {
        StudyKind::SolidRatio => vec![
            muted_line(card.subtitle),
            ratio_bar(success, failure, width, '█', false),
            label_line(success, failure, total),
        ],
        StudyKind::SplitLine => vec![
            muted_line(card.subtitle),
            ratio_bar(success, failure, width, '█', true),
            Line::from(vec![
                accent_span(" success "),
                Span::styled(format!("{success}"), Style::default().fg(colors::TEXT)),
                Span::raw("   "),
                danger_span(" failure "),
                Span::styled(format!("{failure}"), Style::default().fg(colors::TEXT)),
            ]),
            muted_line(card.note),
        ],
        StudyKind::TickRail => vec![
            muted_line(card.subtitle),
            tick_rail(success, failure, width),
            label_line(success, failure, total),
        ],
        StudyKind::CapsuleRail => vec![
            muted_line(card.subtitle),
            capsule_rail(success, failure, width),
            label_line(success, failure, total),
        ],
        StudyKind::CountFirst => vec![
            muted_line(card.subtitle),
            Line::from(vec![
                Span::styled(
                    format!("{success}/{total}"),
                    Style::default()
                        .fg(colors::SUCCESS)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(" instances solved", Style::default().fg(colors::TEXT)),
            ]),
            ratio_bar(success, failure, width, '▀', false),
            muted_line(card.note),
        ],
        StudyKind::Ladder => vec![
            muted_line(card.subtitle),
            ladder_line("success", success, total, width),
            ladder_line("failure", failure, total, width),
            muted_line(card.note),
        ],
        StudyKind::RunTape => {
            let columns = status_columns(success, failure, width.min(28) as usize);
            vec![
                muted_line(card.subtitle),
                status_tape(&columns),
                muted_line("Each cell is one eval case in order."),
                muted_line(card.note),
            ]
        }
        StudyKind::VerticalColumns => {
            let columns = status_columns(success, failure, width.min(16) as usize);
            let mut lines = vec![muted_line(card.subtitle)];
            lines.extend(vertical_columns(&columns));
            lines.push(muted_line(card.note));
            lines
        }
        StudyKind::AnimatedSweepMeter => vec![
            muted_line(card.subtitle),
            animated_sweep_bar(success, failure, width, progress),
            label_line(success, failure, total),
            muted_line(card.note),
        ],
        StudyKind::AnimatedRiseColumns => {
            let columns = status_columns(success, failure, width.min(16) as usize);
            let mut lines = vec![muted_line(card.subtitle)];
            lines.extend(animated_rise_columns(&columns, progress));
            lines.push(muted_line(card.note));
            lines
        }
        StudyKind::AnimatedCascadeLadder => vec![
            muted_line(card.subtitle),
            blank_line(),
            animated_ladder_line("success", success, total, width, progress),
            blank_line(),
            animated_ladder_line("failure", failure, total, width, (progress - 0.18).max(0.0)),
            blank_line(),
            label_line(success, failure, total),
            muted_line(card.note),
        ],
        StudyKind::AnimatedSweepOverlay => vec![
            muted_line(card.subtitle),
            blank_line(),
            animated_sweep_bar(success, failure, width, progress),
            blank_line(),
            label_line(success, failure, total),
            muted_line(card.note),
        ],
    };

    Paragraph::new(Text::from(lines))
        .wrap(Wrap { trim: false })
        .render(inner, document);
}

fn visible_rect(doc_rect: Rect, viewport: Rect, scroll: u16) -> Option<Rect> {
    let left = viewport.x + doc_rect.x;
    let top = viewport.y as i32 + doc_rect.y as i32 - scroll as i32;
    let bottom = top + doc_rect.height as i32;
    let viewport_bottom = viewport.y as i32 + viewport.height as i32;
    let visible_top = top.max(viewport.y as i32);
    let visible_bottom = bottom.min(viewport_bottom);

    if visible_top >= visible_bottom {
        return None;
    }

    Some(Rect::new(
        left,
        visible_top as u16,
        doc_rect.width.min(viewport.width),
        (visible_bottom - visible_top) as u16,
    ))
}

fn blit_scrolled(document: &Buffer, viewport: Rect, scroll: u16, destination: &mut Buffer) {
    for dy in 0..viewport.height {
        let src_y = scroll.saturating_add(dy);
        if src_y >= document.area.height {
            break;
        }
        for dx in 0..viewport.width.min(document.area.width) {
            destination[(viewport.x + dx, viewport.y + dy)] = document[(dx, src_y)].clone();
        }
    }
}

fn animation_progress(card: &StudyCard, runtime: &StudyRuntime, elapsed: Duration) -> f32 {
    if !card.animated {
        return 1.0;
    }

    let now_ms = elapsed_ms(elapsed);
    if runtime.replay_requested.replace(false) || runtime.started_ms.get().is_none() {
        runtime.started_ms.set(Some(now_ms));
        if card.kind == StudyKind::AnimatedSweepOverlay {
            runtime.effect.replace(Some(new_tachyon_sweep_effect()));
            runtime.last_effect_ms.set(None);
        }
        return 0.0;
    }

    let started = runtime.started_ms.get().unwrap_or(now_ms);
    let elapsed_ms = now_ms.saturating_sub(started);
    ((elapsed_ms as f32) / (card.duration_ms.max(1) as f32)).clamp(0.0, 1.0)
}

fn inner_chart_width(width: u16, reserve: u16, min: u16) -> u16 {
    width.saturating_sub(reserve).max(min)
}

fn title_line(text: &'static str) -> Line<'static> {
    Line::from(vec![Span::styled(
        text,
        Style::default()
            .fg(colors::TEXT)
            .add_modifier(Modifier::BOLD),
    )])
}

fn muted_line(text: &'static str) -> Line<'static> {
    Line::from(vec![Span::styled(text, Style::default().fg(colors::MUTED))])
}

fn blank_line() -> Line<'static> {
    Line::default()
}

fn stat_pair_line(
    left_label: &'static str,
    left_value: &str,
    right_label: &'static str,
    right_value: &str,
) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("{left_label:>10} "),
            Style::default().fg(colors::MUTED),
        ),
        Span::styled(left_value.to_owned(), Style::default().fg(colors::TEXT)),
        Span::raw("   "),
        Span::styled(
            format!("{right_label:>10} "),
            Style::default().fg(colors::MUTED),
        ),
        Span::styled(right_value.to_owned(), Style::default().fg(colors::TEXT)),
    ])
}

fn ratio_bar(
    success: u64,
    failure: u64,
    width: u16,
    glyph: char,
    split_only: bool,
) -> Line<'static> {
    let total = success + failure;
    let cells = width.max(12) as u64;
    let success_cells = if total == 0 {
        0
    } else {
        (success * cells + total / 2) / total
    };

    let mut spans = Vec::with_capacity(cells as usize + 4);
    for index in 0..cells {
        let color = if index < success_cells {
            colors::SUCCESS
        } else {
            colors::DANGER
        };
        let symbol = if split_only && index == success_cells && index > 0 {
            '│'
        } else {
            glyph
        };
        spans.push(Span::styled(symbol.to_string(), Style::default().fg(color)));
    }
    Line::from(spans)
}

fn animated_sweep_bar(success: u64, failure: u64, width: u16, progress: f32) -> Line<'static> {
    let total = success + failure;
    let cells = width.max(12) as u64;
    let success_cells = if total == 0 {
        0
    } else {
        (success * cells + total / 2) / total
    };
    let revealed = ((cells as f32) * ease_out_cubic(progress)).round() as u64;
    let mut spans = Vec::with_capacity(cells as usize);
    for index in 0..cells {
        if index >= revealed {
            spans.push(Span::styled("·", Style::default().fg(colors::BORDER)));
            continue;
        }
        let color = if index < success_cells {
            colors::SUCCESS
        } else {
            colors::DANGER
        };
        spans.push(Span::styled("█", Style::default().fg(color)));
    }
    Line::from(spans)
}

fn label_line(success: u64, failure: u64, total: u64) -> Line<'static> {
    Line::from(vec![
        accent_span(" pass "),
        Span::styled(format!(" {success} "), Style::default().fg(colors::TEXT)),
        danger_span(" fail "),
        Span::styled(format!(" {failure} "), Style::default().fg(colors::TEXT)),
        Span::styled(
            format!("  total {total}"),
            Style::default().fg(colors::MUTED),
        ),
    ])
}

fn tick_rail(success: u64, failure: u64, width: u16) -> Line<'static> {
    ratio_bar(success, failure, width, '╍', true)
}

fn capsule_rail(success: u64, failure: u64, width: u16) -> Line<'static> {
    ratio_bar(success, failure, width, '●', false)
}

fn ladder_line(label: &'static str, value: u64, total: u64, width: u16) -> Line<'static> {
    animated_ladder_line(label, value, total, width, 1.0)
}

fn animated_ladder_line(
    label: &'static str,
    value: u64,
    total: u64,
    width: u16,
    progress: f32,
) -> Line<'static> {
    let cells = width.max(12) as u64;
    let filled = if total == 0 {
        0
    } else {
        (value * cells + total / 2) / total
    };
    let visible_fill = ((filled as f32) * ease_out_cubic(progress)).round() as u64;
    let color = if label == "success" {
        colors::SUCCESS
    } else {
        colors::DANGER
    };
    let mut spans = vec![
        Span::styled(format!("{label:>7} "), Style::default().fg(colors::MUTED)),
        Span::styled(
            format!("{value:>2} "),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ),
    ];
    for index in 0..cells {
        let symbol = if index < visible_fill {
            '█'
        } else if index < filled {
            '·'
        } else {
            ' '
        };
        spans.push(Span::styled(symbol.to_string(), Style::default().fg(color)));
    }
    Line::from(spans)
}

fn status_columns(success: u64, failure: u64, count: usize) -> Vec<bool> {
    let total = (success + failure) as usize;
    if total == 0 || count == 0 {
        return Vec::new();
    }
    let successes = success as usize;
    let mut result = Vec::with_capacity(count);
    for index in 0..count {
        let sample = (index * total) / count;
        result.push(sample < successes);
    }
    result
}

fn status_tape(columns: &[bool]) -> Line<'static> {
    let mut spans = Vec::with_capacity(columns.len());
    for status in columns {
        let (label, color) = if *status {
            ("▉", colors::SUCCESS)
        } else {
            ("▉", colors::DANGER)
        };
        spans.push(Span::styled(label, Style::default().fg(color)));
    }
    Line::from(spans)
}

fn vertical_columns(columns: &[bool]) -> Vec<Line<'static>> {
    animated_rise_columns(columns, 1.0)
}

fn animated_rise_columns(columns: &[bool], progress: f32) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let max_height = 4;
    for row in (0..max_height).rev() {
        let mut spans = Vec::with_capacity(columns.len() * 2);
        for (index, status) in columns.iter().enumerate() {
            let local = ((progress * 1.15) - ((index as f32) * 0.06)).clamp(0.0, 1.0);
            let height = (ease_out_back(local) * max_height as f32)
                .round()
                .clamp(0.0, max_height as f32) as usize;
            let symbol = if row < height { '█' } else { '·' };
            let color = if *status {
                colors::SUCCESS
            } else {
                colors::DANGER
            };
            spans.push(Span::styled(symbol.to_string(), Style::default().fg(color)));
            spans.push(Span::raw(" "));
        }
        lines.push(Line::from(spans));
    }
    lines
}

fn accent_span(text: &'static str) -> Span<'static> {
    Span::styled(
        text,
        Style::default()
            .fg(colors::BG)
            .bg(colors::SUCCESS)
            .add_modifier(Modifier::BOLD),
    )
}

fn danger_span(text: &'static str) -> Span<'static> {
    Span::styled(
        text,
        Style::default()
            .fg(colors::BG)
            .bg(colors::DANGER)
            .add_modifier(Modifier::BOLD),
    )
}

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

fn ease_out_back(t: f32) -> f32 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

fn study_index_by_id(id: &str) -> Option<usize> {
    STUDIES.iter().position(|study| study.id == id)
}

fn study_card_index(id: ElementId) -> Option<usize> {
    match id {
        ElementId::PrototypeNode(crate::site::graph::PrototypeNodeId::StudyCard(index))
            if usize::from(index) < STUDY_COUNT =>
        {
            Some(usize::from(index))
        }
        _ => None,
    }
}

fn wheel_step(delta: f32) -> u16 {
    if delta < 32.0 {
        3
    } else if delta < 96.0 {
        6
    } else {
        10
    }
}

fn elapsed_ms(elapsed: Duration) -> u32 {
    elapsed.as_millis().min(u128::from(u32::MAX)) as u32
}

fn new_tachyon_sweep_effect() -> Effect {
    fx::sequence(&[
        fx::ping_pong(fx::sweep_in(
            Motion::LeftToRight,
            8,
            0,
            ratatui::style::Color::Rgb(7, 10, 14),
            EffectTimer::from_ms(900, Interpolation::QuadIn),
        )),
        fx::coalesce((400, Interpolation::SineOut)),
    ])
}

#[derive(Debug, Clone, Deserialize)]
struct HeroSnapshot {
    batch_id: String,
    selected_provider: String,
    selected_model: String,
    instances_total: u64,
    instances_succeeded: u64,
    instances_failed: u64,
}

impl HeroSnapshot {
    fn success_rate(&self) -> f64 {
        if self.instances_total == 0 {
            0.0
        } else {
            self.instances_succeeded as f64 / self.instances_total as f64
        }
    }
}
