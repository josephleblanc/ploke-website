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
    chrome::{colors, nav_chip, outer_shell_block, panel_block},
    contracts::{Pane, Prototype, RenderContext, TimedPane},
};

const HERO_JSON: &str = include_str!("../../../data/evals/derived/hero.json");
const NOISE_GLYPHS: &[u8] = b"@#$%&*+=:;?/|<>[]{}^~";

pub struct HeroNoiseToSignalV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    emergence: EmergencePane,
    graph: GraphPane,
    actions: ActionsPane,
    footer: FooterPane,
}

impl HeroNoiseToSignalV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            emergence: EmergencePane,
            graph: GraphPane,
            actions: ActionsPane,
            footer: FooterPane,
        }
    }
}

impl Prototype for HeroNoiseToSignalV1 {
    fn name(&self) -> &'static str {
        "hero_noise_to_signal_v1"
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

        self.header
            .render_timed(frame, layout.header, &ctx, elapsed);
        self.emergence
            .render_timed(frame, layout.emergence, &ctx, elapsed);
        self.graph.render_timed(frame, layout.graph, &ctx, elapsed);
        self.actions
            .render_timed(frame, layout.actions, &ctx, elapsed);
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
            "header" => self.header.render_timed(frame, area, &ctx, elapsed),
            "emergence" => self.emergence.render_timed(frame, area, &ctx, elapsed),
            "graph" => self.graph.render_timed(frame, area, &ctx, elapsed),
            "actions" => self.actions.render_timed(frame, area, &ctx, elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, elapsed),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown pane id: expected header, emergence, graph, actions, footer",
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
    header: Rect,
    emergence: Rect,
    graph: Rect,
    actions: Rect,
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
            .constraints([Constraint::Percentage(54), Constraint::Percentage(46)])
            .split(vertical[1]);

        let right = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(12), Constraint::Length(9)])
            .split(body[1]);

        Self {
            header: vertical[0],
            emergence: body[0],
            graph: right[0],
            actions: right[1],
            footer: vertical[2],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "emergence" => Some(self.emergence),
            "graph" => Some(self.graph),
            "actions" => Some(self.actions),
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

struct EmergencePane;

impl Pane<HeroSnapshot> for EmergencePane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for EmergencePane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let resolve = stage_progress(elapsed, 180, 1900);
        let structure = stage_progress(elapsed, 950, 2200);
        let lock = stage_progress(elapsed, 1800, 2000);

        let text = Text::from(vec![
            reveal_line(
                "RAW REPO TEXT BECOMES STRUCTURE",
                2,
                resolve,
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::BOLD),
                Style::default().fg(colors::MUTED),
            ),
            Line::raw(""),
            reveal_line(
                "Ploke parses a Rust codebase into a navigable code graph so an LLM can reason over symbols, relationships, and scope instead of guessing from flat files.",
                11,
                (resolve * 0.82 + structure * 0.18).clamp(0.0, 1.0),
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
                Style::default().fg(colors::MUTED),
            ),
            Line::raw(""),
            reveal_line(
                "Before:",
                17,
                resolve,
                Style::default().fg(colors::MUTED),
                Style::default().fg(colors::MUTED),
            ),
            repo_noise_line(1, resolve),
            repo_noise_line(2, resolve * 0.92),
            repo_noise_line(3, resolve * 0.84),
            Line::raw(""),
            reveal_line(
                "After:",
                29,
                structure,
                Style::default().fg(colors::ACCENT),
                Style::default().fg(colors::MUTED),
            ),
            reveal_line(
                "node crate::planner::build_graph()  -> module semantic index",
                41,
                structure,
                Style::default().fg(colors::TEXT),
                Style::default().fg(colors::MUTED),
            ),
            reveal_line(
                "edge parser -> symbol table        -> reference resolution",
                53,
                (structure * 0.9).clamp(0.0, 1.0),
                Style::default().fg(colors::TEXT),
                Style::default().fg(colors::MUTED),
            ),
            reveal_line(
                "context pack -> graph neighborhood -> auditable model action",
                67,
                lock,
                Style::default().fg(colors::TEXT),
                Style::default().fg(colors::MUTED),
            ),
            Line::raw(""),
            bullet_reveal(
                "Native parsing into a code graph, not loose repository summaries.",
                71,
                structure,
            ),
            bullet_reveal(
                "Built for terminal-first engineering workflows and Rust-heavy codebases.",
                83,
                (structure * 0.8 + lock * 0.2).clamp(0.0, 1.0),
            ),
            bullet_reveal(
                "Designed to make model output more grounded, inspectable, and licensable.",
                97,
                lock,
            ),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Noise -> Signal"))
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
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let field = stage_progress(elapsed, 120, 1500);
        let graph = stage_progress(elapsed, 1000, 1700);
        let proof = stage_progress(elapsed, 1600, 1900);
        let success = ctx.data.instances_succeeded;
        let failure = ctx.data.instances_failed;

        let mut lines = vec![
            reveal_line(
                "Structural emergence",
                131,
                graph,
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
                Style::default().fg(colors::MUTED),
            ),
            Line::raw(""),
        ];
        lines.extend(graph_field_lines(
            area.width.saturating_sub(4),
            field,
            graph,
        ));
        lines.push(Line::raw(""));
        lines.push(reveal_line(
            "Most recent eval signal",
            149,
            proof,
            Style::default().fg(colors::MUTED),
            Style::default().fg(colors::MUTED),
        ));
        lines.push(proof_bar_line(
            success,
            failure,
            area.width.saturating_sub(14),
            proof,
        ));
        lines.push(reveal_line(
            &format!(
                "{} of {} instances solved  //  {:.1}% success",
                success,
                ctx.data.instances_total,
                ctx.data.success_rate() * 100.0
            ),
            163,
            proof,
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
            Style::default().fg(colors::MUTED),
        ));

        frame.render_widget(
            Paragraph::new(Text::from(lines))
                .block(panel_block("Graph Emergence"))
                .wrap(Wrap { trim: false }),
            area,
        );
    }
}

struct ActionsPane;

impl Pane<HeroSnapshot> for ActionsPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for ActionsPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let ready = stage_progress(elapsed, 1850, 1800);
        let text = Text::from(vec![
            reveal_line(
                "Routes",
                173,
                ready,
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
                Style::default().fg(colors::MUTED),
            ),
            Line::raw(""),
            chip_line("GitHub", "inspect the code graph approach", 181, ready),
            chip_line("Blog", "read the eval and design notes", 197, ready * 0.94),
            chip_line("License", "GPL-3.0 + commercial path", 211, ready * 0.88),
            chip_line(
                "Contact",
                "talk to us about business use",
                227,
                ready * 0.82,
            ),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Next Step"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct FooterPane;

impl Pane<HeroSnapshot> for FooterPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let footer = Line::from(vec![
            Span::styled("Concept:", Style::default().fg(colors::MUTED)),
            Span::raw(" "),
            Span::styled(
                "noise_to_signal_reveal",
                Style::default().fg(colors::ACCENT),
            ),
            Span::raw("   "),
            Span::styled("Theme:", Style::default().fg(colors::MUTED)),
            Span::raw(" "),
            Span::styled(
                "raw repo noise -> structural clarity",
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

fn reveal_line(
    clean: &str,
    seed: u64,
    progress: f32,
    clean_style: Style,
    noise_style: Style,
) -> Line<'static> {
    Line::from(reveal_spans(
        clean,
        seed,
        progress,
        clean_style,
        noise_style,
    ))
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

fn bullet_reveal(text: &str, seed: u64, progress: f32) -> Line<'static> {
    let mut spans = vec![Span::styled("■ ", Style::default().fg(colors::ACCENT))];
    spans.extend(reveal_spans(
        text,
        seed,
        progress,
        Style::default().fg(colors::TEXT),
        Style::default().fg(colors::MUTED),
    ));
    Line::from(spans)
}

fn repo_noise_line(seed: u64, progress: f32) -> Line<'static> {
    let clean = match seed {
        1 => "src/graph_builder.rs::collect_symbols(...)",
        2 => "mod parser; use crate::index::CodeGraph;",
        _ => "fn emit_context_pack(node_id: SymbolId) -> PromptFrame",
    };
    reveal_line(
        clean,
        seed * 13,
        progress * 0.68,
        Style::default().fg(colors::TEXT),
        Style::default().fg(colors::BORDER),
    )
}

fn graph_field_lines(width: u16, field: f32, graph: f32) -> Vec<Line<'static>> {
    let usable = width.max(28) as usize;
    let skeleton = [
        "  (crate)─────(parser)─────(symbols)   ",
        "      │             │             │    ",
        "  (files)─────(refs)───────(calls)     ",
        "      │                           │     ",
        "   (tests)──────────────────(prompt)   ",
    ];

    skeleton
        .iter()
        .enumerate()
        .map(|(row, base)| {
            let padded = format!("{base:<usable$}");
            let mut spans = Vec::with_capacity(padded.len());
            for (col, ch) in padded.chars().enumerate() {
                if ch == ' ' {
                    spans.push(Span::raw(" "));
                    continue;
                }
                let threshold =
                    ((row + col) as f32 + 2.0) / ((padded.len() + skeleton.len()) as f32);
                let resolved = graph >= threshold;
                if resolved {
                    let style = if matches!(ch, '(' | ')') {
                        Style::default()
                            .fg(colors::ACCENT)
                            .add_modifier(Modifier::BOLD)
                    } else if matches!(ch, '─' | '│') {
                        Style::default().fg(colors::SUCCESS)
                    } else {
                        Style::default().fg(colors::TEXT)
                    };
                    spans.push(Span::styled(ch.to_string(), style));
                } else {
                    let glyph = noise_char((row * 17 + col) as u64, col + row * 7);
                    let style = if field > threshold * 0.7 {
                        Style::default().fg(colors::MUTED)
                    } else {
                        Style::default().fg(colors::BORDER)
                    };
                    spans.push(Span::styled(glyph, style));
                }
            }
            Line::from(spans)
        })
        .collect()
}

fn proof_bar_line(success: u64, failure: u64, width: u16, progress: f32) -> Line<'static> {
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

fn chip_line(label: &str, body: &str, seed: u64, progress: f32) -> Line<'static> {
    let mut spans = vec![Span::styled(
        format!(" {label} "),
        Style::default()
            .fg(colors::BG)
            .bg(colors::ACCENT)
            .add_modifier(Modifier::BOLD),
    )];
    spans.push(Span::raw(" "));
    spans.extend(reveal_spans(
        body,
        seed,
        progress,
        Style::default().fg(colors::TEXT),
        Style::default().fg(colors::MUTED),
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

#[derive(Clone, Debug, Deserialize)]
struct HeroSnapshot {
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
