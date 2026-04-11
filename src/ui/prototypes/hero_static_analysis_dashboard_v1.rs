use std::{io, time::Duration};

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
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

pub struct HeroStaticAnalysisDashboardV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    syntax_tree: SyntaxTreePane,
    symbol_table: SymbolTablePane,
    call_graph: CallGraphPane,
    model_context: ModelContextPane,
    eval_result: EvalResultPane,
    footer: FooterPane,
}

impl HeroStaticAnalysisDashboardV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            syntax_tree: SyntaxTreePane,
            symbol_table: SymbolTablePane,
            call_graph: CallGraphPane,
            model_context: ModelContextPane,
            eval_result: EvalResultPane,
            footer: FooterPane,
        }
    }
}

impl Prototype for HeroStaticAnalysisDashboardV1 {
    fn name(&self) -> &'static str {
        "hero_static_analysis_dashboard_v1"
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
        self.syntax_tree
            .render_timed(frame, layout.syntax_tree, &ctx, elapsed);
        self.symbol_table
            .render_timed(frame, layout.symbol_table, &ctx, elapsed);
        self.call_graph
            .render_timed(frame, layout.call_graph, &ctx, elapsed);
        self.model_context
            .render_timed(frame, layout.model_context, &ctx, elapsed);
        self.eval_result
            .render_timed(frame, layout.eval_result, &ctx, elapsed);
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

        let layout = PageLayout::new(outer_shell_block().inner(full_viewport));
        let ctx = RenderContext {
            data: &self.hero,
            elapsed,
        };

        match pane_id {
            "header" => self.header.render_timed(frame, area, &ctx, elapsed),
            "syntax-tree" => self.syntax_tree.render_timed(frame, area, &ctx, elapsed),
            "symbol-table" => self.symbol_table.render_timed(frame, area, &ctx, elapsed),
            "call-graph" => self.call_graph.render_timed(frame, area, &ctx, elapsed),
            "model-context" => self.model_context.render_timed(frame, area, &ctx, elapsed),
            "eval-result" => self.eval_result.render_timed(frame, area, &ctx, elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, elapsed),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!(
                        "unknown pane id: {pane_id}; known panes: {}",
                        layout.known_panes()
                    ),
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
    syntax_tree: Rect,
    call_graph: Rect,
    symbol_table: Rect,
    model_context: Rect,
    eval_result: Rect,
    footer: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(5),
                Constraint::Length(14),
                Constraint::Length(11),
                Constraint::Min(16),
                Constraint::Length(3),
            ])
            .split(inner);

        let top = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
            .split(vertical[1]);

        let middle = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
            .split(vertical[2]);

        Self {
            header: vertical[0],
            syntax_tree: top[0],
            call_graph: top[1],
            symbol_table: middle[0],
            model_context: middle[1],
            eval_result: vertical[3],
            footer: vertical[4],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "syntax-tree" => Some(self.syntax_tree),
            "symbol-table" => Some(self.symbol_table),
            "call-graph" => Some(self.call_graph),
            "model-context" => Some(self.model_context),
            "eval-result" => Some(self.eval_result),
            "footer" => Some(self.footer),
            _ => None,
        }
    }

    fn known_panes(&self) -> &'static str {
        "header, syntax-tree, symbol-table, call-graph, model-context, eval-result, footer"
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

        let claim = Line::from(vec![
            Span::styled(
                "STATIC ANALYSIS",
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "  //  auditable code-graph evidence for Rust teams and buyers",
                Style::default().fg(colors::TEXT),
            ),
        ]);

        let meta = Line::from(vec![
            Span::styled("Batch", Style::default().fg(colors::MUTED)),
            Span::raw(" "),
            Span::styled("ripgrep-all", Style::default().fg(colors::TEXT)),
            Span::raw("  "),
            Span::styled("Model", Style::default().fg(colors::MUTED)),
            Span::raw(" "),
            Span::styled("alibaba/qwen3.6-plus", Style::default().fg(colors::TEXT)),
            Span::raw("  "),
            Span::styled("Proof", Style::default().fg(colors::MUTED)),
            Span::raw(" "),
            Span::styled(
                "8 pass / 6 fail / 14 total",
                Style::default().fg(colors::TEXT),
            ),
        ]);

        frame.render_widget(
            Paragraph::new(Text::from(vec![nav, claim, meta, Line::raw("")])).block(
                Block::default()
                    .borders(Borders::BOTTOM)
                    .border_style(Style::default().fg(colors::BORDER)),
            ),
            area,
        );
    }
}

impl TimedPane<HeroSnapshot> for HeaderPane {}

struct SyntaxTreePane;

impl Pane<HeroSnapshot> for SyntaxTreePane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for SyntaxTreePane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        _elapsed: Duration,
    ) {
        let tree = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "SYNTAX TREE",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  repo shape", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            tree_plain("├── src/ui/prototypes/"),
            tree_plain("│   ├── hero_static_"),
            tree_plain("│   └── analysis_dashboard_v1.rs"),
            tree_plain("├── data/evals/derived/"),
            tree_highlight("│   └── ", "hero.json", "  //  proof source"),
            tree_plain("└── web-projects/"),
            Line::raw(""),
            Line::from(vec![
                Span::styled("Thread", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled("hero.json", Style::default().fg(colors::ACCENT)),
                Span::styled(
                    " flows into proof and context",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("Evidence", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(
                    format!("batch {}", ctx.data.batch_id),
                    Style::default().fg(colors::TEXT),
                ),
                Span::raw("  "),
                Span::styled(
                    format!("{} instances", ctx.data.instances_total),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(tree)
                .block(panel_block("Syntax Tree"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct SymbolTablePane;

impl Pane<HeroSnapshot> for SymbolTablePane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for SymbolTablePane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        _elapsed: Duration,
    ) {
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "SYMBOL TABLE",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  export map", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            symbol_row("hero.json", "proof source"),
            symbol_row("RenderContext", "shared snapshot clock"),
            symbol_row("pane_rect", "testable layout contract"),
            symbol_row("instance_results", "pass/fail evidence"),
            Line::raw(""),
            Line::from(vec![
                Span::styled("Uses", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(
                    "analysis, proof, routing, and pane isolation",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("Model", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(
                    format!("{}/{}", ctx.data.selected_provider, ctx.data.selected_model),
                    Style::default().fg(colors::TEXT),
                ),
                Span::raw("  "),
                Span::styled("hero.json", Style::default().fg(colors::ACCENT)),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Symbol Table"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct CallGraphPane;

impl Pane<HeroSnapshot> for CallGraphPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for CallGraphPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        _elapsed: Duration,
    ) {
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "CALL GRAPH",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  traversal order", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            graph_line("render()           -> analysis bands"),
            graph_highlight("hero.json", " -> proof rail"),
            graph_line("pane_rect()        -> isolated testing"),
            graph_line("instance_results   -> pass / fail audit"),
            graph_line("selected provider  -> commercial context"),
            Line::raw(""),
            Line::from(vec![
                Span::styled("Focus", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(
                    "graph-aware path selection",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("Evidence", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(
                    format!(
                        "{} pass / {} fail",
                        ctx.data.instances_succeeded, ctx.data.instances_failed
                    ),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Call Graph"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct ModelContextPane;

impl Pane<HeroSnapshot> for ModelContextPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for ModelContextPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        _elapsed: Duration,
    ) {
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "MODEL CONTEXT",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  input budget", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            kv(
                "provider/model",
                &format!("{}/{}", ctx.data.selected_provider, ctx.data.selected_model),
            ),
            kv("context mode", "structured neighborhood"),
            kv("input source", "hero.json + graph"),
            kv("policy", "grounded, auditable answers"),
            kv("proof rail", "pass/fail surfaced together"),
            Line::raw(""),
            Line::from(vec![
                Span::styled("Commercial fit", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(
                    "evidence-backed, not speculative",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Model Context"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct EvalResultPane;

impl Pane<HeroSnapshot> for EvalResultPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for EvalResultPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        _elapsed: Duration,
    ) {
        let rate = ctx.data.success_rate();
        let passed = bar(rate, 26);
        let failed = bar(1.0 - rate, 26);
        let pass_results: Vec<&HeroInstanceResult> = ctx
            .data
            .instance_results
            .iter()
            .filter(|result| result.status == "completed")
            .collect();
        let fail_results: Vec<&HeroInstanceResult> = ctx
            .data
            .instance_results
            .iter()
            .filter(|result| result.status == "failed")
            .collect();

        let mut rows = vec![
            Line::from(vec![
                Span::styled(
                    "EVAL RESULT",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  //  public snapshot", Style::default().fg(colors::MUTED)),
            ]),
            Line::raw(""),
            metric_line("batch", &ctx.data.batch_id),
            metric_line("total", &ctx.data.instances_total.to_string()),
            metric_line("pass", &ctx.data.instances_succeeded.to_string()),
            metric_line("fail", &ctx.data.instances_failed.to_string()),
            metric_line("rate", &format!("{:.1}%", rate * 100.0)),
            Line::raw(""),
            Line::from(vec![
                Span::styled("pass", Style::default().fg(colors::SUCCESS)),
                Span::raw(" "),
                Span::styled(passed, Style::default().fg(colors::SUCCESS)),
                Span::raw("  "),
                Span::styled(
                    format!("{} succeeded", ctx.data.instances_succeeded),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("fail", Style::default().fg(colors::DANGER)),
                Span::raw(" "),
                Span::styled(failed, Style::default().fg(colors::DANGER)),
                Span::raw("  "),
                Span::styled(
                    format!("{} failed", ctx.data.instances_failed),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("Selected", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled("3 pass / 3 fail", Style::default().fg(colors::TEXT)),
                Span::raw("  "),
                Span::styled("hero.json", Style::default().fg(colors::ACCENT)),
            ]),
        ];

        for (index, (pass_result, fail_result)) in pass_results
            .into_iter()
            .take(3)
            .zip(fail_results.into_iter().take(3))
            .enumerate()
        {
            rows.push(evidence_pair_line(index, pass_result, fail_result));
        }

        rows.push(Line::raw(""));
        rows.push(Line::from(vec![
            Span::styled("Proof source", Style::default().fg(colors::MUTED)),
            Span::raw("  "),
            Span::styled("hero.json", Style::default().fg(colors::ACCENT)),
            Span::styled(
                " keeps the dashboard auditable",
                Style::default().fg(colors::TEXT),
            ),
        ]));

        frame.render_widget(
            Paragraph::new(Text::from(rows))
                .block(panel_block("Eval Result"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct FooterPane;

impl Pane<HeroSnapshot> for FooterPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "GPL-3.0",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  //  business license available  //  ",
                    Style::default().fg(colors::MUTED),
                ),
                Span::styled(
                    format!("{} proof tasks", ctx.data.instance_results.len()),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("Contact", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled("github.com/ploke", Style::default().fg(colors::TEXT)),
                Span::raw("  "),
                Span::styled("blog", Style::default().fg(colors::TEXT)),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .alignment(Alignment::Left)
                .block(
                    Block::default()
                        .borders(Borders::TOP)
                        .border_style(Style::default().fg(colors::BORDER)),
                )
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

impl TimedPane<HeroSnapshot> for FooterPane {}

fn tree_plain(text: &'static str) -> Line<'static> {
    Line::from(vec![Span::styled(text, Style::default().fg(colors::TEXT))])
}

fn tree_highlight(
    prefix: &'static str,
    symbol: &'static str,
    suffix: &'static str,
) -> Line<'static> {
    Line::from(vec![
        Span::styled(prefix, Style::default().fg(colors::TEXT)),
        Span::styled(
            symbol,
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(suffix, Style::default().fg(colors::MUTED)),
    ])
}

fn symbol_row(symbol: &'static str, meaning: &'static str) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("{symbol:>28}  "),
            Style::default().fg(colors::MUTED),
        ),
        Span::styled(meaning, Style::default().fg(colors::TEXT)),
    ])
}

fn graph_line(text: &'static str) -> Line<'static> {
    Line::from(vec![
        Span::styled("• ", Style::default().fg(colors::ACCENT)),
        Span::styled(text, Style::default().fg(colors::TEXT)),
    ])
}

fn graph_highlight(symbol: &'static str, suffix: &'static str) -> Line<'static> {
    Line::from(vec![
        Span::styled("• ", Style::default().fg(colors::ACCENT)),
        Span::styled(
            symbol,
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(suffix, Style::default().fg(colors::TEXT)),
    ])
}

fn kv(label: &'static str, value: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:>12} "), Style::default().fg(colors::MUTED)),
        Span::styled(value.to_owned(), Style::default().fg(colors::TEXT)),
    ])
}

fn metric_line(label: &'static str, value: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:>5} "), Style::default().fg(colors::MUTED)),
        Span::styled(value.to_owned(), Style::default().fg(colors::TEXT)),
    ])
}

fn evidence_pair_line(
    index: usize,
    pass_result: &HeroInstanceResult,
    fail_result: &HeroInstanceResult,
) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("{:02}", index + 1),
            Style::default().fg(colors::MUTED),
        ),
        Span::raw(" "),
        result_badge("PASS", colors::SUCCESS),
        Span::raw(" "),
        Span::styled(
            pass_result.task_id.clone(),
            Style::default().fg(colors::TEXT),
        ),
        Span::raw("  │  "),
        Span::styled(
            format!("{:02}", index + 1),
            Style::default().fg(colors::MUTED),
        ),
        Span::raw(" "),
        result_badge("FAIL", colors::DANGER),
        Span::raw(" "),
        Span::styled(
            fail_result.task_id.clone(),
            Style::default().fg(colors::TEXT),
        ),
    ])
}

fn result_badge(text: &'static str, color: Color) -> Span<'static> {
    Span::styled(
        format!(" {text} "),
        Style::default()
            .fg(colors::BG)
            .bg(color)
            .add_modifier(Modifier::BOLD),
    )
}

fn bar(ratio: f64, width: usize) -> String {
    let filled = (ratio.clamp(0.0, 1.0) * width as f64).round() as usize;
    let mut out = String::with_capacity(width);
    for idx in 0..width {
        if idx < filled {
            out.push('█');
        } else {
            out.push('░');
        }
    }
    out
}

#[derive(Debug, Deserialize)]
struct HeroSnapshot {
    batch_id: String,
    selected_model: String,
    selected_provider: String,
    instances_total: u64,
    instances_succeeded: u64,
    instances_failed: u64,
    instance_results: Vec<HeroInstanceResult>,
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

#[derive(Debug, Deserialize)]
struct HeroInstanceResult {
    task_id: String,
    status: String,
}
