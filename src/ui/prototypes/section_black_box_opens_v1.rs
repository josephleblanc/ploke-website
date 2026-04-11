use std::{io, time::Duration};

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};
use serde::Deserialize;

use crate::ui::{
    chrome::{colors, outer_shell_block, panel_block},
    contracts::{Pane, Prototype, RenderContext, TimedPane},
};

const HERO_JSON: &str = include_str!("../../../data/evals/derived/hero.json");

pub struct SectionBlackBoxOpensV1 {
    hero: HeroSnapshot,
    intro: IntroPane,
    black_box: BlackBoxPane,
    graph: GraphPane,
    proof: ProofPane,
    reveal: RevealPane,
    footer: FooterPane,
}

impl SectionBlackBoxOpensV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            intro: IntroPane,
            black_box: BlackBoxPane,
            graph: GraphPane,
            proof: ProofPane,
            reveal: RevealPane,
            footer: FooterPane,
        }
    }
}

impl Prototype for SectionBlackBoxOpensV1 {
    fn name(&self) -> &'static str {
        "section_black_box_opens_v1"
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
        let ctx = RenderContext {
            data: &self.hero,
            elapsed,
        };

        self.intro.render_timed(frame, layout.intro, &ctx, elapsed);
        self.reveal
            .render_timed(frame, layout.reveal, &ctx, elapsed);
        self.footer
            .render_timed(frame, layout.footer, &ctx, elapsed);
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

        let ctx = RenderContext {
            data: &self.hero,
            elapsed,
        };

        match pane_id {
            "intro" => self.intro.render_timed(frame, area, &ctx, elapsed),
            "black_box" => self.black_box.render_timed(frame, area, &ctx, elapsed),
            "graph" => self.graph.render_timed(frame, area, &ctx, elapsed),
            "proof" => self.proof.render_timed(frame, area, &ctx, elapsed),
            "reveal" => self.reveal.render_timed(frame, area, &ctx, elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, elapsed),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown pane id: expected intro, black_box, graph, proof, reveal, footer",
                ))
            }
        }

        Ok(())
    }

    fn pane_rect(&self, full_viewport: Rect, pane_id: &str) -> Option<Rect> {
        let layout = PageLayout::new(outer_shell_block().inner(full_viewport));
        layout.pane_rect(pane_id)
    }
}

struct PageLayout {
    intro: Rect,
    reveal: Rect,
    footer: Rect,
    black_box: Rect,
    graph: Rect,
    proof: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(4),
                Constraint::Min(16),
                Constraint::Length(3),
            ])
            .split(inner);

        let split = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(34), Constraint::Percentage(66)])
            .split(vertical[1]);

        let right = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(11), Constraint::Length(8)])
            .split(split[1]);

        Self {
            intro: vertical[0],
            reveal: vertical[1],
            footer: vertical[2],
            black_box: split[0],
            graph: right[0],
            proof: right[1],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "intro" => Some(self.intro),
            "reveal" => Some(self.reveal),
            "black_box" => Some(self.black_box),
            "graph" => Some(self.graph),
            "proof" => Some(self.proof),
            "footer" => Some(self.footer),
            _ => None,
        }
    }
}

struct IntroPane;

impl Pane<HeroSnapshot> for IntroPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for IntroPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        _elapsed: Duration,
    ) {
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "TRANSITION SECTION",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  follow-up scroll", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                "code graph instead of the fog",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::from(vec![
                Span::styled("A small black box opens into graph context and proof after the hero has earned attention.", Style::default().fg(colors::TEXT)),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Section"))
                .alignment(Alignment::Left)
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct BlackBoxPane;

impl Pane<HeroSnapshot> for BlackBoxPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for BlackBoxPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let open = stage_progress(elapsed, 160, 1200);
        let graph = stage_progress(elapsed, 700, 1100);
        let proof = stage_progress(elapsed, 1120, 900);
        let band = stage_progress(elapsed, 220, 850);

        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "BLACK BOX",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  closed -> open", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                "small box",
                Style::default().fg(colors::TEXT),
            )]),
            Line::from(vec![Span::styled(
                "code graph instead of the fog",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::from(vec![Span::styled(
                "decorative noise band",
                Style::default().fg(colors::MUTED),
            )]),
            decorative_band_line(area.width.saturating_sub(4), band),
            Line::from(vec![Span::styled(
                "repo input -> structure -> proof",
                Style::default().fg(colors::ACCENT),
            )]),
            Line::raw(""),
            box_state_line(open, graph, proof),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Opening Box"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct GraphPane;

impl Pane<HeroSnapshot> for GraphPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for GraphPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let settle = stage_progress(elapsed, 450, 700);
        let lines = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "GRAPH VIEW",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  //  structure appears",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
            graph_line("crate root", "parser", settle),
            graph_line("parser", "symbols", settle * 0.96),
            graph_line("symbols", "scope", settle * 0.9),
            Line::raw(""),
            graph_field_line("callers", "callees", "tests", settle),
            graph_field_line("files", "refs", "prompt pack", settle * 0.92),
            graph_field_line("docs", "notes", "review", settle * 0.88),
            Line::raw(""),
            Line::from(vec![Span::styled(
                "The box opens into a readable neighborhood instead of a decorative noise field.",
                Style::default().fg(colors::TEXT),
            )]),
        ]);

        frame.render_widget(
            Paragraph::new(lines)
                .block(panel_block("Graph"))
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
        _elapsed: Duration,
    ) {
        let bar_width = area.width.saturating_sub(14);
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "PROOF",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  eval snapshot", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            proof_row(
                "batch",
                &ctx.data.batch_id,
                Style::default().fg(colors::TEXT),
            ),
            proof_row(
                "model",
                &format!("{}/{}", ctx.data.selected_provider, ctx.data.selected_model),
                Style::default().fg(colors::TEXT),
            ),
            proof_row(
                "signal",
                &format!("{:.1}%", ctx.data.success_rate() * 100.0),
                Style::default()
                    .fg(colors::SUCCESS)
                    .add_modifier(Modifier::BOLD),
            ),
            Line::raw(""),
            proof_bar(
                ctx.data.instances_succeeded,
                ctx.data.instances_failed,
                bar_width,
            ),
            Line::from(vec![
                Span::styled("pass", Style::default().fg(colors::SUCCESS)),
                Span::raw(" "),
                Span::styled(
                    ctx.data.instances_succeeded.to_string(),
                    Style::default().fg(colors::TEXT),
                ),
                Span::raw("   "),
                Span::styled("fail", Style::default().fg(colors::DANGER)),
                Span::raw(" "),
                Span::styled(
                    ctx.data.instances_failed.to_string(),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Signal"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct RevealPane;

impl Pane<HeroSnapshot> for RevealPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for RevealPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let split = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(34), Constraint::Percentage(66)])
            .split(area);

        let right = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(11), Constraint::Length(8)])
            .split(split[1]);

        BlackBoxPane.render_timed(frame, split[0], ctx, elapsed);
        GraphPane.render_timed(frame, right[0], ctx, elapsed);
        ProofPane.render_timed(frame, right[1], ctx, elapsed);
    }
}

struct FooterPane;

impl Pane<HeroSnapshot> for FooterPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let footer = Line::from(vec![
            Span::styled("Role:", Style::default().fg(colors::MUTED)),
            Span::raw(" "),
            Span::styled("transition section", Style::default().fg(colors::ACCENT)),
            Span::raw("   "),
            Span::styled("Use:", Style::default().fg(colors::MUTED)),
            Span::raw(" "),
            Span::styled(
                "follow-up scroll after the hero",
                Style::default().fg(colors::TEXT),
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

fn box_state_line(open: f32, graph: f32, proof: f32) -> Line<'static> {
    let mut spans = vec![Span::styled("state ", Style::default().fg(colors::MUTED))];
    spans.push(Span::styled(
        if open < 0.35 { "closed" } else { "opening" },
        Style::default()
            .fg(if open < 0.35 {
                colors::BORDER
            } else {
                colors::ACCENT
            })
            .add_modifier(Modifier::BOLD),
    ));
    spans.push(Span::raw("  "));
    spans.push(Span::styled("graph ", Style::default().fg(colors::MUTED)));
    spans.push(Span::styled(
        format!("{:>3}%", (graph * 100.0).round() as u16),
        Style::default()
            .fg(colors::TEXT)
            .add_modifier(Modifier::BOLD),
    ));
    spans.push(Span::raw("  "));
    spans.push(Span::styled("proof ", Style::default().fg(colors::MUTED)));
    spans.push(Span::styled(
        format!("{:>3}%", (proof * 100.0).round() as u16),
        Style::default()
            .fg(colors::SUCCESS)
            .add_modifier(Modifier::BOLD),
    ));
    Line::from(spans)
}

fn graph_line(left: &str, right: &str, progress: f32) -> Line<'static> {
    let arrow = if progress < 0.35 {
        "·"
    } else if progress < 0.7 {
        "─"
    } else {
        "→"
    };
    let mut spans = Vec::new();
    spans.push(Span::styled(
        format!("{left:>10}"),
        Style::default().fg(colors::TEXT),
    ));
    spans.push(Span::raw("  "));
    spans.push(Span::styled(arrow, Style::default().fg(colors::ACCENT)));
    spans.push(Span::raw("  "));
    spans.push(Span::styled(
        right.to_string(),
        Style::default().fg(colors::TEXT),
    ));
    Line::from(spans)
}

fn graph_field_line(left: &str, middle: &str, right: &str, progress: f32) -> Line<'static> {
    let accent = if progress > 0.65 {
        colors::ACCENT
    } else {
        colors::BORDER
    };
    Line::from(vec![
        Span::styled(format!("  {left:<10}"), Style::default().fg(colors::TEXT)),
        Span::styled(" ── ", Style::default().fg(accent)),
        Span::styled(middle.to_string(), Style::default().fg(colors::TEXT)),
        Span::styled(" ── ", Style::default().fg(accent)),
        Span::styled(right.to_string(), Style::default().fg(colors::TEXT)),
    ])
}

fn proof_row(label: &'static str, value: &str, value_style: Style) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label}: "), Style::default().fg(colors::MUTED)),
        Span::styled(value.to_string(), value_style),
    ])
}

fn proof_bar(success: u64, failure: u64, width: u16) -> Line<'static> {
    let cells = width.max(18) as usize;
    let total = (success + failure).max(1) as usize;
    let success_cells = success as usize * cells / total;
    let mut spans = Vec::with_capacity(cells + 2);
    spans.push(Span::styled("[", Style::default().fg(colors::BORDER)));
    for index in 0..cells {
        let style = if index < success_cells {
            Style::default().fg(colors::SUCCESS)
        } else {
            Style::default().fg(colors::DANGER)
        };
        spans.push(Span::styled("█", style));
    }
    spans.push(Span::styled("]", Style::default().fg(colors::BORDER)));
    Line::from(spans)
}

fn decorative_band_line(width: u16, progress: f32) -> Line<'static> {
    let cells = width.max(16) as usize;
    if progress >= 0.96 {
        return Line::from(vec![Span::styled(
            "stabilized",
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
        )]);
    }

    let mut spans = Vec::with_capacity(cells);
    for index in 0..cells {
        if index % 5 == 0 {
            spans.push(Span::styled(" ", Style::default()));
        } else {
            spans.push(Span::styled(
                noise_char(19, index),
                Style::default().fg(colors::BORDER),
            ));
        }
    }
    Line::from(spans)
}

fn noise_char(seed: u64, index: usize) -> String {
    const NOISE_GLYPHS: &[u8] = b"@#$%&*+=:;?/|<>[]{}^~";
    let value = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add((index as u64).wrapping_mul(1442695040888963407));
    let glyph = NOISE_GLYPHS[(value as usize) % NOISE_GLYPHS.len()] as char;
    glyph.to_string()
}

#[derive(Debug, Deserialize)]
struct HeroSnapshot {
    batch_id: String,
    selected_model: String,
    selected_provider: String,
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
