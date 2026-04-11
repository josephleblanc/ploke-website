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
const FOCUS_ITEMS: [FocusItem; 6] = [
    FocusItem::new(
        "render()",
        "src/ui/prototypes/hero_human_model_correlated_v1.rs",
        "one snapshot drives the page",
        "layout -> human/model panes",
    ),
    FocusItem::new(
        "pane_rect()",
        "src/ui/prototypes/hero_human_model_correlated_v1.rs",
        "stable pane bounds for snapshots",
        "pane ids -> isolated tests",
    ),
    FocusItem::new(
        "tree_rows()",
        "src/ui/prototypes/hero_human_model_correlated_v1.rs",
        "human tree stays readable",
        "tree -> files",
    ),
    FocusItem::new(
        "graph_nodes()",
        "src/ui/prototypes/hero_human_model_correlated_v1.rs",
        "same repo as edges",
        "edges -> structure",
    ),
    FocusItem::new(
        "ratio_bar_line()",
        "src/ui/prototypes/hero_human_model_correlated_v1.rs",
        "proof stays compact",
        "proof -> eval",
    ),
    FocusItem::new(
        "handle_input()",
        "src/ui/contracts.rs",
        "routes input without cloning",
        "focus -> input",
    ),
];

pub struct HeroHumanModelCorrelatedV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    bridge: BridgePane,
    human: HumanPane,
    model: ModelPane,
    proof: ProofPane,
    footer: FooterPane,
}

impl HeroHumanModelCorrelatedV1 {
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

impl Prototype for HeroHumanModelCorrelatedV1 {
    fn name(&self) -> &'static str {
        "hero_human_model_correlated_v1"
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
                Constraint::Min(17),
                Constraint::Length(7),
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
        let focus = focus_item(elapsed);
        let pulse = ((elapsed.as_millis() / 380) % 2) == 0;
        let focus_style = if pulse {
            Style::default()
                .fg(colors::BG)
                .bg(colors::ACCENT)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD)
        };

        let body = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "CORRELATED VIEWS",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  // same repo, different lens",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::from(vec![
                Span::styled("human", Style::default().fg(colors::TEXT)),
                Span::raw(" files explain where the code lives; "),
                Span::styled("model", Style::default().fg(colors::TEXT)),
                Span::raw(" graph edges explain how it connects."),
            ]),
            Line::from(vec![
                Span::styled("active symbol:", Style::default().fg(colors::MUTED)),
                Span::raw(" "),
                Span::styled(focus.symbol, focus_style),
                Span::raw("  "),
                Span::styled(focus.note, Style::default().fg(colors::MUTED)),
            ]),
            Line::from(vec![
                Span::styled("source file:", Style::default().fg(colors::MUTED)),
                Span::raw(" "),
                Span::styled(focus.file, Style::default().fg(colors::TEXT)),
                Span::raw("  "),
                Span::styled(focus.graph, Style::default().fg(colors::MUTED)),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(body)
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
        let focus = focus_item(elapsed);
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "HUMAN FILE VIEW",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  // source tree and local symbols",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
            tree_line(
                "repo/",
                0,
                focus.symbol,
                "",
                Style::default().fg(colors::TEXT),
            ),
            tree_line(
                "├── src/",
                1,
                focus.symbol,
                "",
                Style::default().fg(colors::TEXT),
            ),
            tree_line(
                "│   └── ui/",
                2,
                focus.symbol,
                "",
                Style::default().fg(colors::TEXT),
            ),
            tree_line(
                "│       └── prototypes/",
                3,
                focus.symbol,
                "",
                Style::default().fg(colors::TEXT),
            ),
            tree_line(
                "│           └── hero_human_model_correlated_v1.rs",
                4,
                focus.symbol,
                "",
                Style::default().fg(colors::TEXT),
            ),
            tree_line(
                "│               ├── render()",
                5,
                focus.symbol,
                "single snapshot",
                Style::default().fg(colors::TEXT),
            ),
            tree_line(
                "│               ├── pane_rect()",
                6,
                focus.symbol,
                "pane bounds",
                Style::default().fg(colors::TEXT),
            ),
            tree_line(
                "│               ├── tree_rows()",
                7,
                focus.symbol,
                "human tree",
                Style::default().fg(colors::TEXT),
            ),
            tree_line(
                "│               └── graph_nodes()",
                8,
                focus.symbol,
                "same edges",
                Style::default().fg(colors::TEXT),
            ),
            tree_line(
                "├── src/ui/contracts.rs",
                9,
                focus.symbol,
                "",
                Style::default().fg(colors::TEXT),
            ),
            tree_line(
                "│   └── handle_input()",
                10,
                focus.symbol,
                "cheap input",
                Style::default().fg(colors::TEXT),
            ),
            tree_line(
                "└── data/evals/derived/hero.json",
                11,
                focus.symbol,
                "",
                Style::default().fg(colors::TEXT),
            ),
            Line::raw(""),
            Line::from(vec![
                Span::styled("what it means:", Style::default().fg(colors::ACCENT)),
                Span::styled(
                    " same symbol, two lenses, one proof line.",
                    Style::default().fg(colors::MUTED),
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
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let focus = focus_item(elapsed);
        let graph = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "MODEL GRAPH VIEW",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  // structural context and neighborhoods",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                "callers        tests         types",
                Style::default().fg(colors::MUTED),
            )]),
            Line::from(vec![Span::styled(
                "  \\            |            /",
                Style::default().fg(colors::MUTED),
            )]),
            graph_row("render()", "pane_rect()", "tree_rows()", focus.symbol),
            Line::from(vec![Span::styled(
                "  /            |            \\",
                Style::default().fg(colors::MUTED),
            )]),
            graph_row(
                "graph_nodes()",
                "ratio_bar_line()",
                "handle_input()",
                focus.symbol,
            ),
            Line::raw(""),
            Line::from(vec![
                Span::styled("active neighborhood:", Style::default().fg(colors::MUTED)),
                Span::raw(" "),
                Span::styled(
                    focus.graph,
                    Style::default()
                        .fg(colors::TEXT)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(graph)
                .block(panel_block("Code Graph"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct ProofPane;

impl Pane<HeroSnapshot> for ProofPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        let columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(34),
                Constraint::Length(24),
                Constraint::Min(36),
            ])
            .split(area);

        let focus = focus_item(ctx.elapsed);
        let summary = Text::from(vec![
            Line::from(vec![Span::styled(
                ctx.data.batch_id.as_str(),
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                format!("provider: {}", ctx.data.selected_provider),
                Style::default().fg(colors::ACCENT),
            )]),
            Line::from(vec![Span::styled(
                format!("model: {}", ctx.data.selected_model),
                Style::default().fg(colors::TEXT),
            )]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                format!("active: {}", focus.symbol),
                Style::default()
                    .fg(colors::BG)
                    .bg(colors::ACCENT)
                    .add_modifier(Modifier::BOLD),
            )]),
        ]);

        let score = Text::from(vec![
            Line::from(vec![Span::styled(
                format!("{:.1}%", ctx.data.success_rate() * 100.0),
                Style::default()
                    .fg(colors::SUCCESS)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                format!(
                    "{} pass / {} fail",
                    ctx.data.instances_succeeded, ctx.data.instances_failed
                ),
                Style::default().fg(colors::TEXT),
            )]),
            Line::raw(""),
            ratio_bar_line(
                ctx.data.instances_succeeded,
                ctx.data.instances_failed,
                columns[1].width,
            ),
        ]);

        let envelope = Text::from(vec![
            Line::from(vec![
                status_chip("GitHub", colors::ACCENT),
                Span::raw(" "),
                status_chip("Blog", colors::ACCENT),
                Span::raw(" "),
                status_chip("License", colors::DANGER),
            ]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("focus:", Style::default().fg(colors::MUTED)),
                Span::raw(" "),
                Span::styled(focus.symbol, Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::styled("neighborhood:", Style::default().fg(colors::MUTED)),
                Span::raw(" "),
                Span::styled(focus.graph, Style::default().fg(colors::TEXT)),
            ]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                "proof is part of the story, not a detached footer.",
                Style::default().fg(colors::MUTED),
            )]),
        ]);

        frame.render_widget(
            Paragraph::new(summary).block(panel_block("Eval Batch")),
            columns[0],
        );
        frame.render_widget(
            Paragraph::new(score).block(panel_block("Score")),
            columns[1],
        );
        frame.render_widget(
            Paragraph::new(envelope)
                .block(panel_block("Correlation"))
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
            Span::styled("same repo", Style::default().fg(colors::ACCENT)),
            Span::raw("  "),
            Span::styled("different lens", Style::default().fg(colors::ACCENT)),
            Span::raw("  "),
            Span::styled("proof stays visible", Style::default().fg(colors::MUTED)),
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

fn focus_item(elapsed: Duration) -> &'static FocusItem {
    let index = ((elapsed.as_millis() / 430) as usize) % FOCUS_ITEMS.len();
    &FOCUS_ITEMS[index]
}

fn tree_line(
    label: &'static str,
    index: usize,
    active_symbol: &'static str,
    note: &'static str,
    fallback: Style,
) -> Line<'static> {
    let symbol = label
        .split_whitespace()
        .last()
        .map(|s| s.trim_matches('`'))
        .unwrap_or(label);
    let active = symbol.contains(active_symbol);
    let style = if active {
        Style::default()
            .fg(colors::BG)
            .bg(colors::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else if index < 3 {
        fallback
    } else {
        Style::default().fg(colors::TEXT)
    };

    let mut spans = vec![Span::styled(label, style)];
    if !note.is_empty() {
        spans.push(Span::raw("  "));
        spans.push(Span::styled(note, Style::default().fg(colors::MUTED)));
    }

    Line::from(spans)
}

fn graph_row(
    left: &'static str,
    center: &'static str,
    right: &'static str,
    active_symbol: &'static str,
) -> Line<'static> {
    Line::from(vec![
        graph_node(left, active_symbol),
        Span::raw("   "),
        graph_node(center, active_symbol),
        Span::raw("   "),
        graph_node(right, active_symbol),
    ])
}

fn graph_node(symbol: &'static str, active_symbol: &'static str) -> Span<'static> {
    let active = symbol == active_symbol;
    let style = if active {
        Style::default()
            .fg(colors::BG)
            .bg(colors::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(colors::TEXT)
    };

    Span::styled(format!("[{symbol:^15}]"), style)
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
            format!("{success} pass / {failure} fail"),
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

#[derive(Clone, Copy)]
struct FocusItem {
    symbol: &'static str,
    file: &'static str,
    note: &'static str,
    graph: &'static str,
}

impl FocusItem {
    const fn new(
        symbol: &'static str,
        file: &'static str,
        note: &'static str,
        graph: &'static str,
    ) -> Self {
        Self {
            symbol,
            file,
            note,
            graph,
        }
    }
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
