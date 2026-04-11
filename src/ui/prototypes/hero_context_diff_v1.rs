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

pub struct HeroContextDiffV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    compare: ComparePane,
    generic: GenericPane,
    ploke: PlokePane,
    proof: ProofPane,
    footer: FooterPane,
}

impl HeroContextDiffV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            compare: ComparePane,
            generic: GenericPane,
            ploke: PlokePane,
            proof: ProofPane,
            footer: FooterPane,
        }
    }
}

impl Prototype for HeroContextDiffV1 {
    fn name(&self) -> &'static str {
        "hero_context_diff_v1"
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
        self.compare
            .render_timed(frame, layout.compare, &ctx, elapsed);
        self.generic
            .render_timed(frame, layout.generic, &ctx, elapsed);
        self.ploke.render_timed(frame, layout.ploke, &ctx, elapsed);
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
            "compare" => self.compare.render_timed(frame, area, &ctx, elapsed),
            "generic" => self.generic.render_timed(frame, area, &ctx, elapsed),
            "ploke" => self.ploke.render_timed(frame, area, &ctx, elapsed),
            "proof" => self.proof.render_timed(frame, area, &ctx, elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, elapsed),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown pane id: expected header, compare, generic, ploke, proof, footer",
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
    compare: Rect,
    generic: Rect,
    ploke: Rect,
    proof: Rect,
    footer: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(5),
                Constraint::Min(16),
                Constraint::Length(11),
                Constraint::Length(3),
            ])
            .split(inner);

        let compare = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(49), Constraint::Percentage(51)])
            .split(vertical[2]);

        Self {
            header: vertical[0],
            compare: vertical[1],
            generic: compare[0],
            ploke: compare[1],
            proof: vertical[3],
            footer: vertical[4],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "compare" => Some(self.compare),
            "generic" => Some(self.generic),
            "ploke" => Some(self.ploke),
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

struct ComparePane;

impl Pane<HeroSnapshot> for ComparePane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for ComparePane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let pulse = elapsed.as_millis() / 700;
        let generic_style = if pulse.is_multiple_of(2) {
            Style::default()
                .fg(colors::BG)
                .bg(colors::DANGER)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(colors::TEXT)
                .bg(colors::PANEL)
                .add_modifier(Modifier::BOLD)
        };
        let ploke_style = if pulse.is_multiple_of(2) {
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

        let text = Text::from(vec![
            Line::from(vec![
                Span::styled("GENERIC AGENT CONTEXT", generic_style),
                Span::raw("  "),
                Span::styled(
                    "file chunks, grep output, read_file spam",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("PLOKE GRAPH CONTEXT", ploke_style),
                Span::raw("  "),
                Span::styled(
                    "relationships, neighborhoods, and targeted evidence",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("What changes:", Style::default().fg(colors::ACCENT)),
                Span::styled(
                    " fewer tokens wasted on irrelevant content; more context on the actual graph.",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::from(vec![
                Span::styled("generic budget", Style::default().fg(colors::DANGER)),
                Span::raw(" "),
                Span::styled(
                    budget_bar(11, 14, 18, colors::DANGER),
                    Style::default().fg(colors::DANGER),
                ),
            ]),
            Line::from(vec![
                Span::styled("ploke budget", Style::default().fg(colors::ACCENT)),
                Span::raw(" "),
                Span::styled(
                    budget_bar(8, 14, 18, colors::ACCENT),
                    Style::default().fg(colors::ACCENT),
                ),
            ]),
            Line::from(vec![
                Span::styled("graph cue", Style::default().fg(colors::TEXT)),
                Span::styled(
                    " module -> trait -> impl -> caller -> test",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Context Diff"))
                .alignment(Alignment::Left)
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct GenericPane;

impl Pane<HeroSnapshot> for GenericPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for GenericPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let emphasis = elapsed.as_millis() / 450;
        let rows = vec![
            "### generic agent context",
            "read_file: src/lib.rs -> raw text",
            "read_file: src/main.rs -> raw text",
            "grep: fn parse -> a string of matches",
            "chunk: 1,200 lines with no graph",
            "repeat: read_file / grep / read_file",
            "waste: repeated lookup burns tokens",
            "risk: the model sees noise before structure",
        ];

        let mut lines = vec![
            Line::from(vec![
                Span::styled(
                    "GENERIC STACK",
                    Style::default()
                        .fg(colors::DANGER)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  // fragmented and repetitive",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
        ];

        for (idx, row) in rows.iter().enumerate() {
            let style = if idx == (emphasis as usize % rows.len()) {
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(colors::MUTED)
            };
            lines.push(Line::from(vec![Span::styled(*row, style)]));
        }

        lines.push(Line::raw(""));
        lines.push(Line::from(vec![
            Span::styled("Effect:", Style::default().fg(colors::DANGER)),
            Span::styled(
                " lots of raw text, little structural guidance.",
                Style::default().fg(colors::TEXT),
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled("Budget:", Style::default().fg(colors::MUTED)),
            Span::styled(" raw", Style::default().fg(colors::DANGER)),
            Span::raw(" "),
            Span::styled(
                budget_bar(12, 14, 16, colors::DANGER),
                Style::default().fg(colors::DANGER),
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled("lookup loop:", Style::default().fg(colors::MUTED)),
            Span::styled(
                " grep -> read_file -> grep",
                Style::default().fg(colors::TEXT),
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled("graph:", Style::default().fg(colors::MUTED)),
            Span::styled(" unavailable", Style::default().fg(colors::DANGER)),
        ]));
        lines.push(Line::from(vec![
            Span::styled("result:", Style::default().fg(colors::MUTED)),
            Span::styled(
                " slower answers, weaker confidence",
                Style::default().fg(colors::TEXT),
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled("Batch:", Style::default().fg(colors::MUTED)),
            Span::styled(
                format!(" {}", ctx.data.batch_id),
                Style::default().fg(colors::TEXT),
            ),
        ]));

        frame.render_widget(
            Paragraph::new(Text::from(lines))
                .block(panel_block("Generic Agent"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct PlokePane;

impl Pane<HeroSnapshot> for PlokePane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for PlokePane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let emphasis = elapsed.as_millis() / 450;
        let rows = vec![
            "### ploke graph context",
            "module: parser -> symbol table",
            "trait: Pane -> render_timed",
            "impl: graph -> callers -> tests",
            "edge: tests -> evidence",
            "edge: evidence -> decision",
            "proof: 8 solved / 6 failed",
            "benefit: compact, inspectable, grounded",
            "benefit: the LLM gets neighborhoods instead of noise",
        ];

        let mut lines = vec![
            Line::from(vec![
                Span::styled(
                    "PLOKE GRAPH",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  // structured and targeted",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
        ];

        for (idx, row) in rows.iter().enumerate() {
            let style = if idx == (emphasis as usize % rows.len()) {
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(colors::MUTED)
            };
            lines.push(Line::from(vec![Span::styled(*row, style)]));
        }

        lines.push(Line::raw(""));
        lines.push(Line::from(vec![
            Span::styled("Batch:", Style::default().fg(colors::MUTED)),
            Span::styled(
                format!(" {}", ctx.data.batch_id),
                Style::default().fg(colors::TEXT),
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled("Provider:", Style::default().fg(colors::MUTED)),
            Span::styled(
                format!(" {}", ctx.data.selected_provider),
                Style::default().fg(colors::TEXT),
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled("Model:", Style::default().fg(colors::MUTED)),
            Span::styled(
                format!(" {}", compact_model_label(&ctx.data.selected_model)),
                Style::default().fg(colors::TEXT),
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled("Budget:", Style::default().fg(colors::MUTED)),
            Span::styled(" graph", Style::default().fg(colors::ACCENT)),
            Span::raw(" "),
            Span::styled(
                budget_bar(8, 14, 16, colors::ACCENT),
                Style::default().fg(colors::ACCENT),
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled("lookup loop:", Style::default().fg(colors::MUTED)),
            Span::styled(
                " symbol -> callers -> tests",
                Style::default().fg(colors::TEXT),
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled("graph:", Style::default().fg(colors::MUTED)),
            Span::styled(" visible", Style::default().fg(colors::ACCENT)),
        ]));
        lines.push(Line::from(vec![
            Span::styled("result:", Style::default().fg(colors::MUTED)),
            Span::styled(
                " faster answers, auditable evidence",
                Style::default().fg(colors::TEXT),
            ),
        ]));

        frame.render_widget(
            Paragraph::new(Text::from(lines))
                .block(panel_block("Ploke Context"))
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
                Constraint::Length(21),
                Constraint::Length(18),
                Constraint::Min(30),
            ])
            .split(area);

        let success = ctx.data.instances_succeeded;
        let failed = ctx.data.instances_failed;
        let total = ctx.data.instances_total;
        let attempted = ctx.data.instances_attempted;
        let rate = ctx.data.success_rate() * 100.0;
        let completed_bar = bar(success, total, 12, colors::SUCCESS);
        let failed_bar = bar(failed, total, 12, colors::DANGER);
        let rows = &ctx.data.instance_results;
        let model = compact_model_label(&ctx.data.selected_model);

        let left = Text::from(vec![
            Line::from(vec![Span::styled(
                "Eval proof",
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("batch", Style::default().fg(colors::MUTED)),
                Span::styled(
                    format!(" {}", ctx.data.batch_id),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("provider", Style::default().fg(colors::MUTED)),
                Span::styled(
                    format!(" {}", ctx.data.selected_provider),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("model", Style::default().fg(colors::MUTED)),
                Span::styled(format!(" {}", model), Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::styled("rate", Style::default().fg(colors::MUTED)),
                Span::styled(
                    format!(" {:.1}%", rate),
                    Style::default()
                        .fg(colors::TEXT)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled("attempted", Style::default().fg(colors::MUTED)),
                Span::styled(format!(" {}", attempted), Style::default().fg(colors::TEXT)),
            ]),
        ]);

        let center = Text::from(vec![
            Line::from(vec![Span::styled(
                "Success",
                Style::default()
                    .fg(colors::SUCCESS)
                    .add_modifier(Modifier::BOLD),
            )]),
            completed_bar.clone(),
            Line::from(vec![Span::styled(
                format!(" pass {}", success),
                Style::default().fg(colors::SUCCESS),
            )]),
            Line::raw(""),
            Line::from(vec![Span::styled(
                "Failure",
                Style::default()
                    .fg(colors::DANGER)
                    .add_modifier(Modifier::BOLD),
            )]),
            failed_bar.clone(),
            Line::from(vec![Span::styled(
                format!(" fail {}", failed),
                Style::default().fg(colors::DANGER),
            )]),
        ]);

        let mut right_lines = vec![
            Line::from(vec![Span::styled(
                "Selected instances",
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::raw(""),
        ];

        for (index, item) in sample_instances(rows).into_iter().enumerate() {
            let status_style = if item.status == "completed" {
                Style::default().fg(colors::SUCCESS)
            } else {
                Style::default().fg(colors::DANGER)
            };
            right_lines.push(Line::from(vec![
                Span::styled(
                    format!("{:>2}. {}", index + 1, truncate(&item.task_id, 20)),
                    Style::default().fg(colors::TEXT),
                ),
                Span::raw(" "),
                Span::styled(item.status.as_str(), status_style),
            ]));
        }

        right_lines.push(Line::raw(""));
        right_lines.push(Line::from(vec![
            Span::styled("What the proof says:", Style::default().fg(colors::ACCENT)),
            Span::styled(
                " structural context produces measurable eval results.",
                Style::default().fg(colors::TEXT),
            ),
        ]));
        right_lines.push(Line::from(vec![
            Span::styled("Mix:", Style::default().fg(colors::MUTED)),
            Span::styled(
                format!(" {} pass / {} fail", success, failed),
                Style::default().fg(colors::TEXT),
            ),
        ]));

        frame.render_widget(
            Paragraph::new(left)
                .block(panel_block("Summary"))
                .wrap(Wrap { trim: true }),
            columns[0],
        );
        frame.render_widget(
            Paragraph::new(center)
                .block(panel_block("Bars"))
                .wrap(Wrap { trim: true }),
            columns[1],
        );
        frame.render_widget(
            Paragraph::new(Text::from(right_lines))
                .block(panel_block("Instances"))
                .wrap(Wrap { trim: true }),
            columns[2],
        );
    }
}

impl TimedPane<HeroSnapshot> for ProofPane {}

struct FooterPane;

impl Pane<HeroSnapshot> for FooterPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let text = Line::from(vec![
            Span::styled(
                "github",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("  /  "),
            Span::styled(
                "blog",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("  /  "),
            Span::styled(
                "license",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("  /  "),
            Span::styled(
                "contact",
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            ),
        ]);

        frame.render_widget(
            Paragraph::new(text).alignment(Alignment::Center).block(
                Block::default()
                    .borders(Borders::TOP)
                    .border_style(Style::default().fg(colors::BORDER)),
            ),
            area,
        );
    }
}

impl TimedPane<HeroSnapshot> for FooterPane {}

#[derive(Debug, Deserialize)]
struct HeroSnapshot {
    batch_id: String,
    selected_model: String,
    selected_provider: String,
    instances_total: u64,
    instances_attempted: u64,
    instances_succeeded: u64,
    instances_failed: u64,
    instance_results: Vec<InstanceResult>,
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
struct InstanceResult {
    task_id: String,
    status: String,
}

fn bar(filled: u64, total: u64, width: usize, glyph: ratatui::style::Color) -> Line<'static> {
    let mut cells = Vec::with_capacity(width);
    let filled_cells = if total == 0 {
        0
    } else {
        ((filled as usize * width) + (total as usize / 2)) / total as usize
    };

    for idx in 0..width {
        let ch = if idx < filled_cells { '█' } else { '░' };
        cells.push(Span::styled(ch.to_string(), Style::default().fg(glyph)));
    }

    Line::from(cells)
}

fn budget_bar(filled: u64, total: u64, width: usize, _glyph: ratatui::style::Color) -> String {
    let mut cells = String::with_capacity(width);
    let filled_cells = if total == 0 {
        0
    } else {
        ((filled as usize * width) + (total as usize / 2)) / total as usize
    };

    for idx in 0..width {
        cells.push(if idx < filled_cells { '█' } else { '░' });
    }

    cells
}

fn compact_model_label(model: &str) -> String {
    model.rsplit('/').next().unwrap_or(model).to_owned()
}

fn sample_instances<'a>(rows: &'a [InstanceResult]) -> Vec<&'a InstanceResult> {
    let mut selected: Vec<&'a InstanceResult> = Vec::new();
    let mut push_unique = |index: usize| {
        if let Some(item) = rows.get(index) {
            if !selected
                .iter()
                .any(|existing| std::ptr::eq(*existing, item))
            {
                selected.push(item);
            }
        }
    };

    for index in 0..3 {
        push_unique(index);
    }

    if rows.len() > 3 {
        for index in rows.len().saturating_sub(3)..rows.len() {
            push_unique(index);
        }
    }

    selected
}

fn truncate(text: &str, max: usize) -> String {
    if text.len() <= max {
        text.to_owned()
    } else {
        let keep = max.saturating_sub(1);
        format!("{}…", &text[..keep])
    }
}
