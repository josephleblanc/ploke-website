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

pub struct HeroSymbolLookupV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    query: QueryPane,
    lookup: LookupPane,
    graph: GraphPane,
    proof: ProofPane,
    footer: FooterPane,
}

impl HeroSymbolLookupV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            query: QueryPane,
            lookup: LookupPane,
            graph: GraphPane,
            proof: ProofPane,
            footer: FooterPane,
        }
    }
}

impl Prototype for HeroSymbolLookupV1 {
    fn name(&self) -> &'static str {
        "hero_symbol_lookup_v1"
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
        self.query.render_timed(frame, layout.query, &ctx, elapsed);
        self.lookup
            .render_timed(frame, layout.lookup, &ctx, elapsed);
        self.graph.render_timed(frame, layout.graph, &ctx, elapsed);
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
            "query" => self.query.render_timed(frame, area, &ctx, elapsed),
            "lookup" => self.lookup.render_timed(frame, area, &ctx, elapsed),
            "graph" => self.graph.render_timed(frame, area, &ctx, elapsed),
            "proof" => self.proof.render_timed(frame, area, &ctx, elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, elapsed),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown pane id: expected header, query, lookup, graph, proof, footer",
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
    query: Rect,
    lookup: Rect,
    graph: Rect,
    proof: Rect,
    footer: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(16),
                Constraint::Length(22),
                Constraint::Length(14),
                Constraint::Length(3),
            ])
            .split(inner);

        let top = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(54), Constraint::Percentage(46)])
            .split(vertical[1]);

        let middle = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(56), Constraint::Percentage(44)])
            .split(vertical[2]);

        Self {
            header: vertical[0],
            query: top[0],
            graph: top[1],
            lookup: middle[0],
            proof: middle[1],
            footer: vertical[4],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "query" => Some(self.query),
            "lookup" => Some(self.lookup),
            "graph" => Some(self.graph),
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

struct QueryPane;

impl Pane<HeroSnapshot> for QueryPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for QueryPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let prompt = stage_progress(elapsed, 120, 800);
        let symbol = stage_progress(elapsed, 520, 860);
        let route = stage_progress(elapsed, 1040, 860);
        let model = compact_model_label(&ctx.data.selected_provider, &ctx.data.selected_model);

        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "SYMBOL QUERY",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  // ask for a function by name",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::from(vec![Span::styled(
                "Ploke turns one symbol query into the exact neighborhood a model needs.",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            query_line("search>", "parse_input", prompt),
            query_line("focus>", "src/parser.rs::parse_input", symbol),
            query_line("route>", "def -> callers -> tests -> docs", route),
            Line::raw(""),
            Line::from(vec![
                Span::styled("model:", Style::default().fg(colors::MUTED)),
                Span::raw(" "),
                Span::styled(model, Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::styled("why it matters:", Style::default().fg(colors::ACCENT)),
                Span::styled(
                    " one symbol lookup can pull the exact neighborhood the model needs.",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Query"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct LookupPane;

impl Pane<HeroSnapshot> for LookupPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for LookupPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let def = stage_progress(elapsed, 760, 620);
        let callers = stage_progress(elapsed, 1400, 620);
        let tests = stage_progress(elapsed, 2060, 660);
        let docs = stage_progress(elapsed, 2760, 680);

        let lines = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "LOOKUP PATH",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  // structural neighborhood",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
            lookup_row(
                "definition",
                "src/parser.rs",
                "parse_input -> symbol table",
                def,
            ),
            lookup_row(
                "callers",
                "src/ui/prototypes/mod.rs",
                "input routing and graph views",
                callers,
            ),
            lookup_row(
                "tests",
                "tests/parser.rs",
                "parse_input keeps context stable",
                tests,
            ),
            lookup_row(
                "docs",
                "docs/decisions/site-role-framing.md",
                "why the symbol lookup belongs in a section",
                docs,
            ),
            Line::raw(""),
            Line::from(vec![
                Span::styled("selected:", Style::default().fg(colors::ACCENT)),
                Span::styled(
                    " parse_input regression keeps the structural neighborhood honest.",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("batch:", Style::default().fg(colors::MUTED)),
                Span::raw(" "),
                Span::styled(ctx.data.batch_id.clone(), Style::default().fg(colors::TEXT)),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(lines)
                .block(panel_block("Lookup"))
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
        let query = stage_progress(elapsed, 1320, 620);
        let definition = stage_progress(elapsed, 1980, 640);
        let callers = stage_progress(elapsed, 2660, 660);
        let tests = stage_progress(elapsed, 3380, 660);
        let docs = stage_progress(elapsed, 4100, 680);

        let lines = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "GRAPH NEIGHBORHOOD",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  // what the model actually sees",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::from(vec![Span::styled(
                "a symbol becomes a compact neighborhood",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            graph_row("query", "●── parse_input", query),
            graph_row("definition", "├── src/parser.rs::parse_input", definition),
            graph_row("callers", "├── main, ui, tests", callers),
            graph_row("tests", "├── parser spec, regression cases", tests),
            graph_row("docs", "└── decision notes, product framing", docs),
            Line::raw(""),
            Line::from(vec![
                Span::styled("edge view:", Style::default().fg(colors::ACCENT)),
                Span::styled(
                    " the lookup becomes a compact neighborhood instead of raw file sprawl.",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("selected instance:", Style::default().fg(colors::MUTED)),
                Span::styled(
                    " parse_input -> parser, callers, tests, docs",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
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
        elapsed: Duration,
    ) {
        let model = compact_model_label(&ctx.data.selected_provider, &ctx.data.selected_model);
        let total = ctx.data.instances_total.max(1);
        let passed = ctx.data.instances_succeeded;
        let failed = ctx.data.instances_failed;
        let percent = ctx.data.success_rate() * 100.0;
        let bar_reveal = stage_progress(elapsed, 520, 1150);

        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "PROOF SNAPSHOT",
                    Style::default()
                        .fg(colors::TEXT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  // eval evidence", Style::default().fg(colors::MUTED)),
            ]),
            Line::from(vec![Span::styled(
                "proof must be readable at frame zero",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            proof_row("batch", &ctx.data.batch_id, 1.0),
            proof_row("model", &model, 1.0),
            proof_row("passed", &passed.to_string(), 1.0),
            proof_row("failed", &failed.to_string(), 1.0),
            proof_row("total", &total.to_string(), 1.0),
            proof_row("rate", &format!("{percent:.1}%"), 1.0),
            Line::raw(""),
            proof_bar(passed, failed, area.width.saturating_sub(12), bar_reveal),
            Line::raw(""),
            Line::from(vec![
                Span::styled("selected:", Style::default().fg(colors::MUTED)),
                Span::styled(
                    " parse_input regression pairs proof with the graph neighborhood.",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("links:", Style::default().fg(colors::MUTED)),
                Span::raw(" "),
                Span::styled(
                    "GitHub / Blog / License / Contact",
                    Style::default().fg(colors::ACCENT),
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

struct FooterPane;

impl Pane<HeroSnapshot> for FooterPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let footer = Line::from(vec![
            Span::styled("GitHub", style_link()),
            Span::raw("  "),
            Span::styled("Blog", style_link()),
            Span::raw("  "),
            Span::styled("License", style_link()),
            Span::raw("  "),
            Span::styled("Contact", style_link()),
            Span::raw("  "),
            Span::styled(
                "structural lookup, not prompt hunting",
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

fn query_line(label: &'static str, value: &'static str, progress: f32) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("{label:<7}"),
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
        Span::styled(
            typed_value(value, progress),
            if progress >= 1.0 {
                Style::default().fg(colors::TEXT)
            } else {
                Style::default().fg(colors::BORDER)
            },
        ),
    ])
}

fn lookup_row(
    label: &'static str,
    target: &'static str,
    note: &'static str,
    progress: f32,
) -> Line<'static> {
    let style = if progress >= 1.0 {
        Style::default().fg(colors::TEXT)
    } else {
        Style::default().fg(colors::MUTED)
    };
    let marker = if progress >= 1.0 {
        Style::default()
            .fg(colors::BG)
            .bg(colors::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(colors::BORDER)
    };

    Line::from(vec![
        Span::styled(format!("{label:<11}"), marker),
        Span::raw(" "),
        Span::styled(target, style),
        Span::raw("  "),
        Span::styled(note, style),
    ])
}

fn graph_row(label: &'static str, text: &'static str, progress: f32) -> Line<'static> {
    let active = if progress >= 1.0 {
        Style::default()
            .fg(colors::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(colors::MUTED)
    };
    Line::from(vec![
        Span::styled(format!("{label:<10}"), active),
        Span::raw(" "),
        Span::styled(
            text,
            if progress >= 1.0 {
                Style::default().fg(colors::TEXT)
            } else {
                Style::default().fg(colors::BORDER)
            },
        ),
    ])
}

fn proof_row(label: &'static str, value: &str, progress: f32) -> Line<'static> {
    let filled = if progress >= 1.0 {
        Style::default().fg(colors::TEXT)
    } else {
        Style::default().fg(colors::BORDER)
    };
    Line::from(vec![
        Span::styled(format!("{label:<8}"), Style::default().fg(colors::MUTED)),
        Span::raw(" "),
        Span::styled(typed_value(value, progress), filled),
    ])
}

fn proof_bar(passed: u32, failed: u32, width: u16, progress: f32) -> Line<'static> {
    let width = width.max(24) as usize;
    let total = passed.saturating_add(failed).max(1) as usize;
    let passed_width = width.saturating_mul(passed as usize) / total;
    let failed_width = width.saturating_sub(passed_width);
    let visible = ((width as f32) * progress).round() as usize;
    let visible = visible.clamp(1, width);

    let passed_segment = "█".repeat(passed_width.min(visible).max(1));
    let fail_visible = visible.saturating_sub(passed_segment.len());
    let failed_segment = "░".repeat(failed_width.min(fail_visible).max(1));

    Line::from(vec![
        Span::styled(
            format!("{passed_segment}{failed_segment}"),
            Style::default().fg(colors::SUCCESS),
        ),
        Span::raw("  "),
        Span::styled(
            format!("{passed} pass / {failed} fail"),
            Style::default().fg(colors::TEXT),
        ),
    ])
}

fn compact_model_label(provider: &str, model: &str) -> String {
    let compact_model = model.rsplit('/').next().unwrap_or(model);
    if provider.is_empty() {
        compact_model.to_owned()
    } else {
        format!("{provider}/{compact_model}")
    }
}

fn typed_value(value: &str, progress: f32) -> String {
    let count = value.chars().count();
    let visible = ((count as f32) * progress).ceil() as usize;
    value.chars().take(visible.min(count)).collect()
}

fn stage_progress(elapsed: Duration, delay_ms: u64, duration_ms: u64) -> f32 {
    if elapsed.as_millis() <= u128::from(delay_ms) {
        return 0.0;
    }
    let progressed = elapsed.as_millis() - u128::from(delay_ms);
    (progressed as f32 / duration_ms as f32).clamp(0.0, 1.0)
}

fn style_link() -> Style {
    Style::default()
        .fg(colors::ACCENT)
        .add_modifier(Modifier::UNDERLINED)
}

#[derive(Debug, Deserialize)]
struct HeroSnapshot {
    batch_id: String,
    selected_model: String,
    selected_provider: String,
    instances_total: u32,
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
