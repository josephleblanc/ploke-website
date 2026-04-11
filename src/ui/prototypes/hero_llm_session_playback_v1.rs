use std::{cell::Cell, io, time::Duration};

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};
use serde::Deserialize;

use crate::ui::{
    chrome::{colors, nav_chip, outer_shell_block, panel_block},
    contracts::{Pane, Prototype, RenderContext, TimedPane},
    input::{ElementId, InputEvent, InteractiveRegion},
};

const HERO_JSON: &str = include_str!("../../../data/evals/derived/hero.json");

pub struct HeroLlmSessionPlaybackV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    session: SessionPane,
    proof: ProofPane,
    trace: TracePane,
    footer: FooterPane,
    playback_start_ms: Cell<Option<u64>>,
    restart_requested: Cell<bool>,
}

impl HeroLlmSessionPlaybackV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            session: SessionPane,
            proof: ProofPane,
            trace: TracePane,
            footer: FooterPane,
            playback_start_ms: Cell::new(None),
            restart_requested: Cell::new(false),
        }
    }

    fn local_elapsed(&self, elapsed: Duration) -> Duration {
        let elapsed_ms = elapsed.as_millis().min(u64::MAX as u128) as u64;

        if self.restart_requested.replace(false) || self.playback_start_ms.get().is_none() {
            self.playback_start_ms.set(Some(elapsed_ms));
            return Duration::ZERO;
        }

        let start_ms = self.playback_start_ms.get().unwrap_or(elapsed_ms);
        Duration::from_millis(elapsed_ms.saturating_sub(start_ms))
    }
}

impl Prototype for HeroLlmSessionPlaybackV1 {
    fn name(&self) -> &'static str {
        "hero_llm_session_playback_v1"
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

        let local_elapsed = self.local_elapsed(elapsed);
        let layout = PageLayout::new(inner);
        let ctx = RenderContext {
            data: &self.hero,
            elapsed: local_elapsed,
        };

        self.header
            .render_timed(frame, layout.header, &ctx, local_elapsed);
        self.session
            .render_timed(frame, layout.session, &ctx, local_elapsed);
        self.proof
            .render_timed(frame, layout.proof, &ctx, local_elapsed);
        self.trace
            .render_timed(frame, layout.trace, &ctx, local_elapsed);
        self.footer
            .render_timed(frame, layout.footer, &ctx, local_elapsed);
    }

    fn render_pane(
        &self,
        frame: &mut Frame,
        _full_viewport: Rect,
        pane_id: &str,
        elapsed: Duration,
    ) -> io::Result<()> {
        let area = frame.area();
        frame.render_widget(Block::new().style(Style::default().bg(colors::BG)), area);

        let local_elapsed = self.local_elapsed(elapsed);
        let ctx = RenderContext {
            data: &self.hero,
            elapsed: local_elapsed,
        };

        match pane_id {
            "header" => self.header.render_timed(frame, area, &ctx, local_elapsed),
            "session" => self.session.render_timed(frame, area, &ctx, local_elapsed),
            "proof" => self.proof.render_timed(frame, area, &ctx, local_elapsed),
            "trace" => self.trace.render_timed(frame, area, &ctx, local_elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, local_elapsed),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown pane id: expected header, session, proof, trace, footer",
                ))
            }
        }

        Ok(())
    }

    fn pane_rect(&self, full_viewport: Rect, pane_id: &str) -> Option<Rect> {
        let layout = PageLayout::new(outer_shell_block().inner(full_viewport));
        layout.pane_rect(pane_id)
    }

    fn collect_interactive_regions(&self, viewport: Rect, out: &mut Vec<InteractiveRegion>) {
        let layout = PageLayout::new(outer_shell_block().inner(viewport));
        out.push(
            InteractiveRegion::new(ElementId::SESSION, layout.session)
                .focusable()
                .primary(),
        );
    }

    fn handle_input(&self, event: InputEvent, target: Option<ElementId>) {
        if matches!(event, InputEvent::Mouse(_)) && target == Some(ElementId::SESSION) {
            self.restart_requested.set(true);
        }
    }
}

struct PageLayout {
    header: Rect,
    session: Rect,
    proof: Rect,
    trace: Rect,
    footer: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(18),
                Constraint::Length(3),
            ])
            .split(inner);

        let body = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(vertical[1]);

        let right = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(11), Constraint::Min(8)])
            .split(body[1]);

        Self {
            header: vertical[0],
            session: body[0],
            proof: right[0],
            trace: right[1],
            footer: vertical[2],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "session" => Some(self.session),
            "proof" => Some(self.proof),
            "trace" => Some(self.trace),
            "footer" => Some(self.footer),
            _ => None,
        }
    }
}

struct HeaderPane;

impl Pane<HeroSnapshot> for HeaderPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let nav = Line::from(vec![
            nav_chip("Product", true),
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

struct SessionPane;

impl Pane<HeroSnapshot> for SessionPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for SessionPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let phase = stage_progress(elapsed, 120, 2200);
        let nav = stage_progress(elapsed, 280, 900);
        let inspect = stage_progress(elapsed, 760, 1100);
        let answer = stage_progress(elapsed, 1500, 1200);
        let close = stage_progress(elapsed, 2080, 600);

        let mut lines = vec![
            Line::from(vec![
                Span::styled(
                    "SESSION PLAYBACK",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  structural navigation, not prompt guessing", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            stage_line(
                "USER",
                "show me how the model gets from repo structure to the answer",
                11,
                phase,
            ),
            stage_line(
                "ASSISTANT",
                "I’ll inspect the structural path: repo -> symbols -> graph -> grounded response.",
                23,
                nav,
            ),
            stage_line(
                "TOOL",
                "open src/parser.rs, follow SymbolTable, compare graph neighborhood",
                37,
                inspect,
            ),
            stage_line(
                "ASSISTANT",
                "The answer is tied to concrete code edges and the eval batch, not a flat summary.",
                53,
                answer,
            ),
            stage_line(
                "USER",
                "what makes the result credible enough to show on the site?",
                71,
                answer * 0.9,
            ),
            stage_line(
                "ASSISTANT",
                "The transcript points to the same data that drives the proof rail: 8 solved, 6 failed.",
                89,
                close,
            ),
            Line::raw(""),
            playback_strip(phase, nav, inspect, answer, close),
        ];

        if area.height > 0 {
            lines.push(Line::raw(""));
            lines.push(Line::from(vec![
                Span::styled("Replay:", Style::default().fg(colors::MUTED)),
                Span::styled(
                    " click this pane to restart playback",
                    Style::default().fg(colors::TEXT),
                ),
            ]));
        }

        frame.render_widget(
            Paragraph::new(Text::from(lines))
                .block(panel_block("Conversation"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct ProofPane;

impl Pane<HeroSnapshot> for ProofPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for ProofPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let reveal = stage_progress(elapsed, 250, 1400);
        let model = format!("{}/{}", ctx.data.selected_provider, ctx.data.selected_model);
        let text = Text::from(vec![
            Line::from(vec![Span::styled(
                "Eval proof",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            proof_row("batch", &ctx.data.batch_id, reveal),
            proof_row("model", &model, reveal * 0.96),
            proof_row("solved", &ctx.data.instances_succeeded.to_string(), reveal * 0.9),
            proof_row("failed", &ctx.data.instances_failed.to_string(), reveal * 0.86),
            Line::raw(""),
            proof_bar(ctx.data.instances_succeeded, ctx.data.instances_failed, area.width.saturating_sub(14), reveal),
            Line::raw(""),
            Line::from(vec![
                Span::styled("grounded", Style::default().fg(colors::ACCENT)),
                Span::raw(" "),
                Span::styled(
                    "The visible session mirrors concrete eval evidence and keeps the route inspectable.",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Evidence"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct TracePane;

impl Pane<HeroSnapshot> for TracePane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for TracePane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let route = stage_progress(elapsed, 320, 1800);
        let graph = stage_progress(elapsed, 920, 1500);
        let answer = stage_progress(elapsed, 1480, 1200);
        let text = Text::from(vec![
            Line::from(vec![Span::styled(
                "Navigation trace",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            trace_step("01", "repo root -> parser module", route),
            trace_step("02", "symbols -> graph neighborhood", graph),
            trace_step("03", "graph neighborhood -> answer", answer),
            Line::raw(""),
            Line::from(vec![
                Span::styled("Signal", Style::default().fg(colors::MUTED)),
                Span::raw(" "),
                Span::styled(
                    "conversation stays aligned with structure, not invented shell noise",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Route"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct FooterPane;

impl Pane<HeroSnapshot> for FooterPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let footer = Line::from(vec![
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
            Span::raw("  "),
            Span::styled(
                "GPL-3.0 + Business License",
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
}

impl TimedPane<HeroSnapshot> for FooterPane {}

fn stage_progress(elapsed: Duration, delay_ms: u64, duration_ms: u64) -> f32 {
    if elapsed.as_millis() <= u128::from(delay_ms) {
        return 0.0;
    }
    let progressed = elapsed.as_millis() - u128::from(delay_ms);
    (progressed as f32 / duration_ms as f32).clamp(0.0, 1.0)
}

fn stage_line(role: &'static str, text: &'static str, seed: u64, progress: f32) -> Line<'static> {
    let mut spans = vec![Span::styled(
        format!("{role:>9} "),
        Style::default()
            .fg(colors::ACCENT)
            .add_modifier(Modifier::BOLD),
    )];
    spans.extend(reveal_spans(
        text,
        seed,
        progress,
        Style::default().fg(colors::TEXT),
        Style::default().fg(colors::BORDER),
    ));
    Line::from(spans)
}

fn reveal_spans(
    clean: &str,
    seed: u64,
    progress: f32,
    clean_style: Style,
    noise_style: Style,
) -> Vec<Span<'static>> {
    let total = clean.chars().count() as f32 + 1.0;
    let mut spans = Vec::with_capacity(clean.len());
    for (index, ch) in clean.chars().enumerate() {
        if ch == ' ' {
            spans.push(Span::raw(" "));
            continue;
        }

        let threshold = (index as f32 + 1.0) / total;
        if progress >= threshold {
            spans.push(Span::styled(ch.to_string(), clean_style));
        } else {
            spans.push(Span::styled(noise_char(seed, index), noise_style));
        }
    }
    spans
}

fn proof_row(label: &'static str, value: &str, progress: f32) -> Line<'static> {
    let mut spans = vec![Span::styled(
        format!("{label:>8} "),
        Style::default().fg(colors::MUTED),
    )];
    spans.extend(reveal_spans(
        value,
        label.bytes().map(u64::from).sum(),
        progress,
        Style::default().fg(colors::TEXT),
        Style::default().fg(colors::BORDER),
    ));
    Line::from(spans)
}

fn proof_bar(success: u64, failure: u64, width: u16, progress: f32) -> Line<'static> {
    let cells = width.max(18) as usize;
    let total = (success + failure).max(1) as usize;
    let success_cells = success as usize * cells / total;
    let revealed = ((cells as f32) * progress).round() as usize;
    let mut spans = Vec::with_capacity(cells + 2);
    spans.push(Span::styled("[", Style::default().fg(colors::BORDER)));
    for index in 0..cells {
        let style = if index < success_cells {
            Style::default().fg(colors::SUCCESS)
        } else {
            Style::default().fg(colors::DANGER)
        };
        if index < revealed {
            spans.push(Span::styled("█", style));
        } else {
            spans.push(Span::styled("·", Style::default().fg(colors::BORDER)));
        }
    }
    spans.push(Span::styled("]", Style::default().fg(colors::BORDER)));
    Line::from(spans)
}

fn playback_strip(phase: f32, nav: f32, inspect: f32, answer: f32, close: f32) -> Line<'static> {
    let stages = [
        ("context", phase, colors::BORDER),
        ("inspect", nav, colors::ACCENT),
        ("reason", inspect, colors::SUCCESS),
        ("answer", answer, colors::DANGER),
        ("seal", close, colors::TEXT),
    ];

    let mut spans = Vec::new();
    for (index, (label, progress, color)) in stages.iter().enumerate() {
        if index > 0 {
            spans.push(Span::raw("  "));
        }
        spans.push(Span::styled(
            format!("{label} "),
            Style::default().fg(*color).add_modifier(Modifier::BOLD),
        ));
        let filled = if *progress >= 0.5 { "■" } else { "·" };
        spans.push(Span::styled(filled, Style::default().fg(*color)));
    }

    Line::from(spans)
}

fn trace_step(index: &'static str, text: &'static str, progress: f32) -> Line<'static> {
    let state = if progress >= 1.0 {
        "complete"
    } else if progress > 0.0 {
        "working"
    } else {
        "queued"
    };
    let mut spans = vec![
        Span::styled(format!("{index} "), Style::default().fg(colors::MUTED)),
        Span::styled(
            format!("{state:>8} "),
            Style::default()
                .fg(if progress >= 1.0 {
                    colors::SUCCESS
                } else {
                    colors::ACCENT
                })
                .add_modifier(Modifier::BOLD),
        ),
    ];
    spans.extend(reveal_spans(
        text,
        index.bytes().map(u64::from).sum(),
        progress,
        Style::default().fg(colors::TEXT),
        Style::default().fg(colors::BORDER),
    ));
    Line::from(spans)
}

fn noise_char(seed: u64, index: usize) -> String {
    let value = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add((index as u64).wrapping_mul(1442695040888963407));
    let glyph = NOISE_GLYPHS[(value as usize) % NOISE_GLYPHS.len()] as char;
    glyph.to_string()
}

const NOISE_GLYPHS: &[u8] = b"@#$%&*+=:;?/|<>[]{}^~";

#[derive(Clone, Debug, Deserialize)]
struct HeroSnapshot {
    batch_id: String,
    selected_model: String,
    selected_provider: String,
    instances_succeeded: u64,
    instances_failed: u64,
}
