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

pub struct HeroGraphNeighborhoodV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    callers: CallersPane,
    focus: FocusPane,
    callees: CalleesPane,
    proof: ProofPane,
    footer: FooterPane,
}

impl HeroGraphNeighborhoodV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            callers: CallersPane,
            focus: FocusPane,
            callees: CalleesPane,
            proof: ProofPane,
            footer: FooterPane,
        }
    }
}

impl Prototype for HeroGraphNeighborhoodV1 {
    fn name(&self) -> &'static str {
        "hero_graph_neighborhood_v1"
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
        self.callers
            .render_timed(frame, layout.callers, &ctx, elapsed);
        self.focus.render_timed(frame, layout.focus, &ctx, elapsed);
        self.callees
            .render_timed(frame, layout.callees, &ctx, elapsed);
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
            "callers" => self.callers.render_timed(frame, area, &ctx, elapsed),
            "focus" => self.focus.render_timed(frame, area, &ctx, elapsed),
            "callees" => self.callees.render_timed(frame, area, &ctx, elapsed),
            "proof" => self.proof.render_timed(frame, area, &ctx, elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, elapsed),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown pane id: expected header, callers, focus, callees, proof, footer",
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
    callers: Rect,
    focus: Rect,
    callees: Rect,
    proof: Rect,
    footer: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(22),
                Constraint::Length(11),
                Constraint::Length(3),
            ])
            .split(inner);

        let body = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(24),
                Constraint::Percentage(52),
                Constraint::Percentage(24),
            ])
            .split(vertical[1]);

        Self {
            header: vertical[0],
            callers: body[0],
            focus: body[1],
            callees: body[2],
            proof: vertical[2],
            footer: vertical[3],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "callers" => Some(self.callers),
            "focus" => Some(self.focus),
            "callees" => Some(self.callees),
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

struct CallersPane;

impl Pane<HeroSnapshot> for CallersPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for CallersPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let phase = neighborhood_phase(elapsed);
        let callers_active = phase == NeighborhoodPhase::Callers;
        let tests_active = phase == NeighborhoodPhase::Tests;

        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(" callers ", section_style(callers_active)),
                Span::raw("  inbound edges into the selected symbol"),
            ]),
            Line::from(vec![
                Span::styled(
                    "  render()",
                    if callers_active {
                        Style::default()
                            .fg(colors::ACCENT)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(colors::MUTED)
                    },
                ),
                Span::raw(" -> "),
                Span::styled(
                    "render_pane()",
                    if callers_active {
                        Style::default().fg(colors::TEXT)
                    } else {
                        Style::default().fg(colors::MUTED)
                    },
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    "  snapshot_pane()",
                    if callers_active {
                        Style::default()
                            .fg(colors::ACCENT)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(colors::MUTED)
                    },
                ),
                Span::raw(" -> "),
                Span::styled(
                    "focus",
                    if callers_active {
                        Style::default().fg(colors::TEXT)
                    } else {
                        Style::default().fg(colors::MUTED)
                    },
                ),
            ]),
            Line::from(vec![
                Span::styled(" tests ", section_style(tests_active)),
                Span::raw("  proof snapshots and sampled frames"),
            ]),
            Line::from(vec![
                Span::styled(
                    "  snapshot_full()",
                    if tests_active {
                        Style::default()
                            .fg(colors::SUCCESS)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(colors::MUTED)
                    },
                ),
                Span::raw(" -> "),
                Span::styled(
                    "proof rail",
                    if tests_active {
                        Style::default().fg(colors::TEXT)
                    } else {
                        Style::default().fg(colors::MUTED)
                    },
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    "  snapshot_anim()",
                    if tests_active {
                        Style::default()
                            .fg(colors::SUCCESS)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(colors::MUTED)
                    },
                ),
                Span::raw(" -> sampled frames"),
            ]),
            Line::from(vec![
                Span::raw("  graph hop: "),
                Span::styled(phase.label(), Style::default().fg(colors::ACCENT)),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Inbound Ring"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct FocusPane;

impl Pane<HeroSnapshot> for FocusPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for FocusPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let phase = neighborhood_phase(elapsed);
        let emphasis = neighborhood_emphasis(phase);
        let title_style = if emphasis {
            Style::default()
                .fg(colors::BG)
                .bg(colors::ACCENT)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD)
        };

        let callers_style = section_style(phase == NeighborhoodPhase::Callers);
        let tests_style = section_style(phase == NeighborhoodPhase::Tests);
        let callees_style = section_style(phase == NeighborhoodPhase::Callees);
        let types_style = section_style(phase == NeighborhoodPhase::Types);
        let modules_style = section_style(phase == NeighborhoodPhase::Modules);

        let text = Text::from(vec![
            Line::from(vec![Span::styled(
                " Ploke gives the model the graph neighborhood around your code. ",
                title_style,
            )]),
            Line::from(""),
            Line::from(vec![
                Span::raw("        "),
                Span::styled("callers", callers_style),
                Span::raw("   ╲       ╱   "),
                Span::styled("tests", tests_style),
            ]),
            Line::from(vec![Span::raw("          ╲   ╱")]),
            Line::from(vec![
                Span::raw("           "),
                Span::styled("collect_neighborhood()", title_style),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::raw("        "),
                Span::styled("callees", callees_style),
                Span::raw("   ╱       ╲   "),
                Span::styled("types", types_style),
            ]),
            Line::from(vec![Span::raw("          ╱   ╲")]),
            Line::from(vec![
                Span::raw("        "),
                Span::styled("modules", modules_style),
                Span::raw("   selected neighborhood"),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::raw(" legend: "),
                Span::styled("callers", callers_style),
                Span::raw("  "),
                Span::styled("tests", tests_style),
                Span::raw("  "),
                Span::styled("callees", callees_style),
                Span::raw("  "),
                Span::styled("types", types_style),
                Span::raw("  "),
                Span::styled("modules", modules_style),
            ]),
            Line::from(vec![Span::raw(" same graph, different highlighted ring")]),
            Line::from(""),
            Line::from(vec![
                Span::raw(" phase: "),
                Span::styled(phase.label(), Style::default().fg(colors::ACCENT)),
            ]),
            Line::from(vec![
                Span::raw(" selected ring: "),
                Span::styled(phase_detail(phase), Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::raw(" focus detail: "),
                Span::styled(phase_focus(phase), Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::raw(" selected hop: "),
                Span::styled(
                    "graph -> eval -> proof",
                    Style::default().fg(colors::ACCENT),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Neighborhood Graph"))
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct CalleesPane;

impl Pane<HeroSnapshot> for CalleesPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for CalleesPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let phase = neighborhood_phase(elapsed);
        let callees_active = phase == NeighborhoodPhase::Callees;
        let types_active = phase == NeighborhoodPhase::Types;
        let modules_active = phase == NeighborhoodPhase::Modules;

        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(" callees ", section_style(callees_active)),
                Span::raw("  what this node pulls in"),
            ]),
            Line::from(vec![Span::styled(
                "  graph::context::neighbors()",
                if callees_active {
                    Style::default()
                        .fg(colors::TEXT)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(colors::MUTED)
                },
            )]),
            Line::from(vec![Span::styled(
                "  build_context_from_graph()",
                if callees_active {
                    Style::default().fg(colors::ACCENT)
                } else {
                    Style::default().fg(colors::MUTED)
                },
            )]),
            Line::from(""),
            Line::from(vec![
                Span::styled(" types ", section_style(types_active)),
                Span::raw("    structural signatures"),
            ]),
            Line::from(vec![Span::styled(
                "  GraphNode / EdgeKind",
                if types_active {
                    Style::default()
                        .fg(colors::TEXT)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(colors::MUTED)
                },
            )]),
            Line::from(""),
            Line::from(vec![
                Span::styled(" modules ", section_style(modules_active)),
                Span::raw("  repo slice owning the prototype"),
            ]),
            Line::from(vec![Span::styled(
                "  prototype file",
                if modules_active {
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(colors::MUTED)
                },
            )]),
            Line::from(vec![Span::styled(
                "  hero_graph_neighborhood_v1.rs",
                if modules_active {
                    Style::default().fg(colors::TEXT)
                } else {
                    Style::default().fg(colors::MUTED)
                },
            )]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Outbound Ring"))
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
        let rate = ctx.data.success_rate();
        let success = ctx.data.instances_succeeded;
        let failed = ctx.data.instances_failed;
        let total = ctx.data.instances_total;
        let ring = phase_detail(neighborhood_phase(ctx.elapsed));

        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    " proof ",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw("  live eval snapshot"),
                Span::raw("   batch "),
                Span::styled(ctx.data.batch_id.clone(), Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::raw("  neighborhood "),
                Span::styled(ring, Style::default().fg(colors::ACCENT)),
            ]),
            Line::from(vec![
                Span::raw("  "),
                Span::styled(
                    bar(success, total, 24),
                    Style::default().fg(colors::SUCCESS),
                ),
                Span::raw("  "),
                Span::styled(
                    format!("{:.1}%", rate * 100.0),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::raw("  pass "),
                Span::styled(success.to_string(), Style::default().fg(colors::SUCCESS)),
                Span::raw("  fail "),
                Span::styled(failed.to_string(), Style::default().fg(colors::DANGER)),
                Span::raw("  total "),
                Span::styled(total.to_string(), Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::raw("  "),
                Span::styled(
                    format!("{}/{}", ctx.data.selected_provider, ctx.data.selected_model),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::raw("  selected scope "),
                Span::styled(
                    "graph neighborhood -> eval task -> proof",
                    Style::default().fg(colors::TEXT),
                ),
            ]),
            Line::from(vec![Span::raw(
                "  Ploke gives the LLM this neighborhood directly, not the fog around it.",
            )]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Selected Proof"))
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
                " github ",
                Style::default().fg(colors::BG).bg(colors::ACCENT),
            ),
            Span::raw("  "),
            Span::styled(
                " blog ",
                Style::default().fg(colors::MUTED).bg(colors::PANEL),
            ),
            Span::raw("  "),
            Span::styled(
                " license ",
                Style::default().fg(colors::MUTED).bg(colors::PANEL),
            ),
            Span::raw("  "),
            Span::styled(
                " contact ",
                Style::default().fg(colors::MUTED).bg(colors::PANEL),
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum NeighborhoodPhase {
    Callers,
    Tests,
    Callees,
    Types,
    Modules,
}

impl NeighborhoodPhase {
    fn label(self) -> &'static str {
        match self {
            NeighborhoodPhase::Callers => "callers",
            NeighborhoodPhase::Tests => "tests",
            NeighborhoodPhase::Callees => "callees",
            NeighborhoodPhase::Types => "types",
            NeighborhoodPhase::Modules => "modules",
        }
    }
}

fn neighborhood_phase(elapsed: Duration) -> NeighborhoodPhase {
    match (elapsed.as_millis() / 420) % 5 {
        0 => NeighborhoodPhase::Callers,
        1 => NeighborhoodPhase::Tests,
        2 => NeighborhoodPhase::Callees,
        3 => NeighborhoodPhase::Types,
        _ => NeighborhoodPhase::Modules,
    }
}

fn neighborhood_emphasis(phase: NeighborhoodPhase) -> bool {
    matches!(
        phase,
        NeighborhoodPhase::Callers | NeighborhoodPhase::Callees
    )
}

fn phase_detail(phase: NeighborhoodPhase) -> &'static str {
    match phase {
        NeighborhoodPhase::Callers => "callers ring",
        NeighborhoodPhase::Tests => "tests ring",
        NeighborhoodPhase::Callees => "callees ring",
        NeighborhoodPhase::Types => "types ring",
        NeighborhoodPhase::Modules => "modules ring",
    }
}

fn phase_focus(phase: NeighborhoodPhase) -> &'static str {
    match phase {
        NeighborhoodPhase::Callers => "render and layout entrypoints",
        NeighborhoodPhase::Tests => "proof snapshots and sampled frames",
        NeighborhoodPhase::Callees => "downstream helpers and graph hops",
        NeighborhoodPhase::Types => "structural signatures in the graph",
        NeighborhoodPhase::Modules => "the owning repository slice",
    }
}

fn section_style(active: bool) -> Style {
    if active {
        Style::default()
            .fg(colors::BG)
            .bg(colors::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
            .fg(colors::TEXT)
            .bg(colors::PANEL)
            .add_modifier(Modifier::BOLD)
    }
}

fn bar(success: u64, total: u64, width: usize) -> String {
    let filled = if total == 0 {
        0
    } else {
        ((success as usize) * width + (total as usize / 2)) / total as usize
    };
    let filled = filled.min(width);

    let mut out = String::with_capacity(width);
    for idx in 0..width {
        out.push(if idx < filled { '█' } else { '░' });
    }
    out
}

#[derive(Debug, Deserialize)]
struct HeroSnapshot {
    batch_id: String,
    selected_model: String,
    selected_provider: String,
    instances_total: u64,
    instances_attempted: u64,
    instances_succeeded: u64,
    instances_failed: u64,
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
