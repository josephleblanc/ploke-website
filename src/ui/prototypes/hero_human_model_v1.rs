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

pub struct HeroHumanModelV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    bridge: BridgePane,
    human: HumanPane,
    model: ModelPane,
    proof: ProofPane,
    footer: FooterPane,
}

impl HeroHumanModelV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            bridge: BridgePane,
            human: HumanPane,
            model: ModelPane,
            proof: ProofPane,
            footer: FooterPane,
        }
    }
}

impl Prototype for HeroHumanModelV1 {
    fn name(&self) -> &'static str {
        "hero_human_model_v1"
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
        self.bridge
            .render_timed(frame, layout.bridge, &ctx, elapsed);
        self.human.render_timed(frame, layout.human, &ctx, elapsed);
        self.model.render_timed(frame, layout.model, &ctx, elapsed);
        self.proof.render_timed(frame, layout.proof, &ctx, elapsed);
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
            "bridge" => self.bridge.render_timed(frame, area, &ctx, elapsed),
            "human" => self.human.render_timed(frame, area, &ctx, elapsed),
            "model" => self.model.render_timed(frame, area, &ctx, elapsed),
            "proof" => self.proof.render_timed(frame, area, &ctx, elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, elapsed),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown pane id: expected header, bridge, human, model, proof, footer",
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
    bridge: Rect,
    human: Rect,
    model: Rect,
    proof: Rect,
    footer: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(4),
                Constraint::Min(16),
                Constraint::Length(8),
                Constraint::Length(3),
            ])
            .split(inner);

        let compare = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(46), Constraint::Percentage(54)])
            .split(vertical[2]);

        Self {
            header: vertical[0],
            bridge: vertical[1],
            human: compare[0],
            model: compare[1],
            proof: vertical[3],
            footer: vertical[4],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "bridge" => Some(self.bridge),
            "human" => Some(self.human),
            "model" => Some(self.model),
            "proof" => Some(self.proof),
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

        let widget = Paragraph::new(nav).block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(Style::default().fg(colors::BORDER)),
        );
        frame.render_widget(widget, area);
    }
}

impl TimedPane<HeroSnapshot> for HeaderPane {}

struct BridgePane;

impl Pane<HeroSnapshot> for BridgePane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for BridgePane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let pulse = elapsed.as_millis() / 450;
        let file_side = if pulse.is_multiple_of(2) {
            Style::default()
                .fg(colors::BG)
                .bg(colors::ACCENT)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(colors::TEXT)
                .bg(colors::PANEL)
                .add_modifier(Modifier::BOLD)
        };
        let graph_side = if pulse.is_multiple_of(2) {
            Style::default()
                .fg(colors::TEXT)
                .bg(colors::PANEL)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(colors::BG)
                .bg(colors::ACCENT)
                .add_modifier(Modifier::BOLD)
        };

        let bridge = Text::from(vec![
            Line::from(vec![
                Span::styled("HUMAN", file_side),
                Span::raw("  "),
                Span::styled(
                    "edits files, names modules, scans structure",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("MODEL", graph_side),
                Span::raw("  "),
                Span::styled(
                    "reads graph edges, relationships, and context",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("COLLABORATION", Style::default().fg(colors::ACCENT)),
                Span::raw("  "),
                Span::styled(
                    "files become graph structure, and graph structure guides grounded actions",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(bridge)
                .block(panel_block("Bridge"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct HumanPane;

impl Pane<HeroSnapshot> for HumanPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for HumanPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let rows = tree_rows(elapsed);
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "HUMAN FILE VIEW",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  // repo layout and intent",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("repo/", Style::default().fg(colors::TEXT)),
                Span::raw(""),
            ]),
            rows[0].clone(),
            rows[1].clone(),
            rows[2].clone(),
            rows[3].clone(),
            rows[4].clone(),
            rows[5].clone(),
            rows[6].clone(),
            rows[7].clone(),
            Line::raw(""),
            Line::from(vec![
                Span::styled("What it means:", Style::default().fg(colors::ACCENT)),
                Span::styled(
                    " humans navigate files; the model never sees raw folders first.",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Repository Anatomy"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct ModelPane;

impl Pane<HeroSnapshot> for ModelPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for ModelPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let nodes = graph_nodes(elapsed);
        let emphasis = elapsed.as_millis() / 320;
        let proof_line = format!(
            "{} solved / {} failed / {:.1}% success",
            ctx.data.instances_succeeded,
            ctx.data.instances_failed,
            ctx.data.success_rate() * 100.0
        );

        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "MODEL GRAPH VIEW",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  // structure and context",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
            nodes[0].clone(),
            nodes[1].clone(),
            nodes[2].clone(),
            nodes[3].clone(),
            nodes[4].clone(),
            Line::raw(""),
            Line::from(vec![Span::styled(
                if emphasis % 2 == 0 {
                    "graph view centers relationships"
                } else {
                    "graph view centers constraints"
                },
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::from(vec![
                Span::styled("Proof anchor:", Style::default().fg(colors::ACCENT)),
                Span::styled(format!(" {proof_line}"), Style::default().fg(colors::TEXT)),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Code Graph"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct ProofPane;

impl Pane<HeroSnapshot> for ProofPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(26),
                Constraint::Length(22),
                Constraint::Min(26),
            ])
            .split(area);

        let summary = Text::from(vec![
            Line::from(vec![Span::styled(
                "Eval batch",
                Style::default().fg(colors::MUTED),
            )]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                _ctx.data.batch_id.clone(),
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                format!(
                    "{}/{}",
                    _ctx.data.selected_provider, _ctx.data.selected_model
                ),
                Style::default().fg(colors::ACCENT),
            )]),
        ]);

        let score = Text::from(vec![
            Line::from(vec![Span::styled(
                "Score",
                Style::default().fg(colors::MUTED),
            )]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                format!("{:.1}%", _ctx.data.success_rate() * 100.0),
                Style::default()
                    .fg(colors::SUCCESS)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                format!(
                    "{} solved / {} fail",
                    _ctx.data.instances_succeeded, _ctx.data.instances_failed
                ),
                Style::default().fg(colors::TEXT),
            )]),
        ]);

        let envelope = Text::from(vec![
            Line::from(vec![Span::styled(
                "Envelope",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            ratio_bar_line(
                _ctx.data.instances_succeeded,
                _ctx.data.instances_failed,
                area.width.saturating_sub(60),
            ),
            Line::raw(""),
            Line::from(vec![
                status_chip("GitHub", colors::ACCENT),
                Span::raw(" "),
                status_chip("Blog", colors::ACCENT),
                Span::raw(" "),
                status_chip("Contact", colors::DANGER),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(summary).block(panel_block("Proof Snapshot")),
            columns[0],
        );
        frame.render_widget(
            Paragraph::new(score).block(panel_block("Score")),
            columns[1],
        );
        frame.render_widget(
            Paragraph::new(envelope)
                .block(panel_block("Evidence"))
                .wrap(Wrap { trim: true }),
            columns[2],
        );
    }
}

impl TimedPane<HeroSnapshot> for ProofPane {}

struct FooterPane;

impl Pane<HeroSnapshot> for FooterPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let footer = Line::from(vec![
            Span::styled("File view", Style::default().fg(colors::ACCENT)),
            Span::raw("  "),
            Span::styled("vs", Style::default().fg(colors::MUTED)),
            Span::raw("  "),
            Span::styled("graph view", Style::default().fg(colors::ACCENT)),
            Span::raw("  "),
            Span::styled(
                "same repo, different lens",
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

fn tree_rows(elapsed: Duration) -> [Line<'static>; 8] {
    let active = ((elapsed.as_millis() / 420) as usize) % 8;
    [
        tree_line("├── src/", 0, active),
        tree_line("│   ├── ui/", 1, active),
        tree_line("│   │   ├── prototypes/", 2, active),
        tree_line("│   │   │   └── hero_human_model_v1.rs", 3, active),
        tree_line("│   │   ├── contracts.rs", 4, active),
        tree_line("│   │   └── input.rs", 5, active),
        tree_line("├── docs/concepts/hero.md", 6, active),
        tree_line("└── data/evals/derived/hero.json", 7, active),
    ]
}

fn tree_line(text: &'static str, index: usize, active: usize) -> Line<'static> {
    let style = if index == active {
        Style::default()
            .fg(colors::BG)
            .bg(colors::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else if index < active {
        Style::default().fg(colors::TEXT)
    } else {
        Style::default().fg(colors::MUTED)
    };

    Line::from(vec![Span::styled(format!("{text}"), style)])
}

fn graph_nodes(elapsed: Duration) -> [Line<'static>; 5] {
    let phase = ((elapsed.as_millis() / 360) as usize) % 5;
    [
        graph_line("repo     ●─────┐", 0, phase),
        graph_line("parse    ├──●───┼── graph", 1, phase),
        graph_line("context  │  ┌───●────┐", 2, phase),
        graph_line("model    └──●───┘  │", 3, phase),
        graph_line("actions      └────●─ eval", 4, phase),
    ]
}

fn graph_line(text: &'static str, index: usize, phase: usize) -> Line<'static> {
    let style = if index == phase {
        Style::default()
            .fg(colors::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else if index < phase {
        Style::default().fg(colors::TEXT)
    } else {
        Style::default().fg(colors::MUTED)
    };

    Line::from(vec![Span::styled(text, style)])
}

fn ratio_bar_line(success: u32, failure: u32, width: u16) -> Line<'static> {
    let usable = width.max(24) as usize;
    let total = success.saturating_add(failure).max(1) as usize;
    let success_width = usable.saturating_mul(success as usize) / total;
    let failure_width = usable.saturating_sub(success_width);

    let bar = format!(
        "{}{}",
        "█".repeat(success_width.max(1)),
        "░".repeat(failure_width.max(1))
    );

    Line::from(vec![
        Span::styled(bar, Style::default().fg(colors::SUCCESS)),
        Span::raw("  "),
        Span::styled(
            format!("{success} success / {failure} failed"),
            Style::default().fg(colors::TEXT),
        ),
    ])
}

fn status_chip(label: &'static str, color: ratatui::style::Color) -> Span<'static> {
    Span::styled(
        format!(" {label} "),
        Style::default()
            .fg(colors::BG)
            .bg(color)
            .add_modifier(Modifier::BOLD),
    )
}

#[derive(Debug, Deserialize)]
struct HeroSnapshot {
    batch_id: String,
    selected_model: String,
    selected_provider: String,
    instances_attempted: u32,
    instances_succeeded: u32,
    instances_failed: u32,
}

impl HeroSnapshot {
    fn success_rate(&self) -> f64 {
        if self.instances_attempted == 0 {
            0.0
        } else {
            self.instances_succeeded as f64 / self.instances_attempted as f64
        }
    }
}
