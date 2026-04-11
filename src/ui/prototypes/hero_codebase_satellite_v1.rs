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

const HOTSPOTS: &[Hotspot] = &[
    Hotspot {
        label: "parser ridge",
        caption: "page geometry and snapshot contracts",
        symbols: "render_pane, pane_rect, Layout, RenderContext",
        modules: "src/ui/contracts.rs, src/ui/prototypes/*",
        proof: "isolated pane snapshots, stable rects, readable shells",
        neighborhood: "shell -> layout -> render",
        trace: "viewport -> shell -> panes",
    },
    Hotspot {
        label: "graph mesa",
        caption: "symbol neighborhoods and graph lookup",
        symbols: "hero_code_graph_cathedral_v1, hero_symbol_lookup_v1",
        modules: "graph views, graph-aware lookup, related context",
        proof: "links structure to the next action instead of raw files",
        neighborhood: "symbol -> callers -> tests",
        trace: "graph scan -> symbol -> neighbors",
    },
    Hotspot {
        label: "proof basin",
        caption: "eval snapshot evidence",
        symbols: "batch_id, instances_total, instances_succeeded",
        modules: "data/evals/derived/hero.json",
        proof: "pass/fail rate, selected tasks, model/provider context",
        neighborhood: "batch -> cases -> failures",
        trace: "eval scan -> proof rail",
    },
    Hotspot {
        label: "route beacon",
        caption: "visitor routing and commercial path",
        symbols: "GitHub, Blog, License, Contact",
        modules: "product routes and conversion surfaces",
        proof: "open source path and business license path stay visible",
        neighborhood: "product -> github -> license",
        trace: "route scan -> conversions",
    },
];

pub struct HeroCodebaseSatelliteV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    map: MapPane,
    detail: DetailPane,
    proof: ProofPane,
    footer: FooterPane,
}

impl HeroCodebaseSatelliteV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            map: MapPane,
            detail: DetailPane,
            proof: ProofPane,
            footer: FooterPane,
        }
    }
}

impl Prototype for HeroCodebaseSatelliteV1 {
    fn name(&self) -> &'static str {
        "hero_codebase_satellite_v1"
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
        self.map.render_timed(frame, layout.map, &ctx, elapsed);
        self.detail
            .render_timed(frame, layout.detail, &ctx, elapsed);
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
            "map" => self.map.render_timed(frame, area, &ctx, elapsed),
            "detail" => self.detail.render_timed(frame, area, &ctx, elapsed),
            "proof" => self.proof.render_timed(frame, area, &ctx, elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, elapsed),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown pane id: expected header, map, detail, proof, footer",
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
    map: Rect,
    detail: Rect,
    proof: Rect,
    footer: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(21),
                Constraint::Length(4),
            ])
            .split(inner);

        let body = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(59), Constraint::Percentage(41)])
            .split(vertical[1]);

        let right = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
            .split(body[1]);

        Self {
            header: vertical[0],
            map: body[0],
            detail: right[0],
            proof: right[1],
            footer: vertical[2],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "map" => Some(self.map),
            "detail" => Some(self.detail),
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

struct MapPane;

impl Pane<HeroSnapshot> for MapPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for MapPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let active = active_hotspot(elapsed);
        let pulse = (elapsed.as_millis() / 350) % 2 == 0;
        let scan = scanline(elapsed, 28);

        let mut lines = vec![
            Line::from(vec![
                Span::styled(
                    "CODEBASE SATELLITE",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  //  low-resolution terrain",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
            contour_line("                 .-~~~~~~-.", None, pulse),
            contour_line(
                "            .--'  parser   '--.         1",
                Some(0),
                active == 0,
            ),
            contour_line("         .-'   ridge    .--.    '-.    /|", None, pulse),
            contour_line("       .'    /\\  /\\    /    \\      '. / |", None, pulse),
            contour_line(
                "      /   __/  \\/  \\__/ graph \\__     X 2",
                Some(1),
                active == 1,
            ),
            contour_line(
                "     /   /  \\\\  modules  /  __   \\  .'\\  |",
                None,
                pulse,
            ),
            contour_line(
                "    |   / proof basin   /  /  \\   |/   \\ |",
                Some(2),
                active == 2,
            ),
            contour_line(
                "    |  /   eval shelf   \\  \\__/   /\\    \\|",
                None,
                pulse,
            ),
            contour_line(
                "     \\ '.__ route beacon '.____.-'  \\  4",
                Some(3),
                active == 3,
            ),
            contour_line("      '.      .-~~~~-.        .----.'", None, pulse),
            contour_line("        '-.__/  repo   \\__..-'", None, pulse),
            Line::raw(""),
        ];

        lines.push(Line::from(vec![
            Span::styled("Trace", Style::default().fg(colors::MUTED)),
            Span::raw("  "),
            Span::styled(
                HOTSPOTS[active].trace,
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::BOLD),
            ),
        ]));

        lines.push(Line::from(vec![
            Span::styled("Scan", Style::default().fg(colors::MUTED)),
            Span::raw("  "),
            Span::styled(scan, Style::default().fg(colors::TEXT)),
        ]));

        lines.push(Line::from(vec![
            Span::styled("Legend", Style::default().fg(colors::MUTED)),
            Span::raw("  "),
            hotspot_chip("1 parser ridge", active == 0),
            Span::raw(" "),
            hotspot_chip("2 graph mesa", active == 1),
            Span::raw(" "),
            hotspot_chip("3 proof basin", active == 2),
            Span::raw(" "),
            hotspot_chip("4 route beacon", active == 3),
        ]));

        lines.push(Line::from(vec![
            Span::styled("Active", Style::default().fg(colors::MUTED)),
            Span::raw("  "),
            Span::styled(
                HOTSPOTS[active].label,
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("  "),
            Span::styled(HOTSPOTS[active].caption, Style::default().fg(colors::TEXT)),
        ]));

        lines.push(Line::from(vec![
            Span::styled("Signal", Style::default().fg(colors::MUTED)),
            Span::raw("  "),
            Span::styled(
                format!("{} | {}", ctx.data.batch_id, ctx.data.success_rate_text()),
                Style::default().fg(colors::TEXT),
            ),
        ]));

        lines.push(Line::from(vec![
            Span::styled("Neighborhood", Style::default().fg(colors::MUTED)),
            Span::raw("  "),
            Span::styled(
                HOTSPOTS[active].neighborhood,
                Style::default().fg(colors::TEXT),
            ),
        ]));

        frame.render_widget(
            Paragraph::new(Text::from(lines))
                .block(panel_block("Satellite Map"))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

struct DetailPane;

impl Pane<HeroSnapshot> for DetailPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for DetailPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let hotspot = &HOTSPOTS[active_hotspot(elapsed)];
        let text = Text::from(vec![
            Line::from(vec![
                Span::styled(
                    "HOTSPOT REVEAL",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  //  mapped neighborhood",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("active", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(hotspot.label, Style::default().fg(colors::ACCENT)),
                Span::raw("  "),
                Span::styled(hotspot.caption, Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::styled("trace", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(
                    hotspot.trace,
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled("neighborhood", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(hotspot.neighborhood, Style::default().fg(colors::TEXT)),
            ]),
            Line::raw(""),
            kv("label", hotspot.label),
            kv("caption", hotspot.caption),
            Line::raw(""),
            Span::styled("symbols", Style::default().fg(colors::MUTED)).into(),
            Line::from(vec![Span::styled(
                hotspot.symbols,
                Style::default().fg(colors::TEXT),
            )]),
            Line::raw(""),
            Span::styled("modules", Style::default().fg(colors::MUTED)).into(),
            Line::from(vec![Span::styled(
                hotspot.modules,
                Style::default().fg(colors::TEXT),
            )]),
            Line::raw(""),
            Span::styled("proof", Style::default().fg(colors::MUTED)).into(),
            Line::from(vec![Span::styled(
                hotspot.proof,
                Style::default().fg(colors::TEXT),
            )]),
            Line::raw(""),
            Line::from(vec![
                Span::styled("active batch", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(ctx.data.batch_id.clone(), Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::styled("provider/model", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(
                    format!("{}/{}", ctx.data.selected_provider, ctx.data.selected_model),
                    Style::default().fg(colors::TEXT),
                ),
            ]),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .block(panel_block("Hotspot Detail"))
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
        let pass = bar(rate, 22);
        let fail = bar(1.0 - rate, 22);
        let active = active_hotspot(_elapsed);
        let hotspot = &HOTSPOTS[active];

        let mut rows = vec![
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
            Line::from(vec![
                Span::styled("hotspot", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(hotspot.label, Style::default().fg(colors::ACCENT)),
                Span::raw("  "),
                Span::styled(hotspot.proof, Style::default().fg(colors::TEXT)),
            ]),
            Line::from(vec![
                Span::styled("trace", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled(hotspot.trace, Style::default().fg(colors::ACCENT)),
            ]),
            Line::raw(""),
            kv("batch", &ctx.data.batch_id),
            kv("total", &ctx.data.instances_total.to_string()),
            kv("pass", &ctx.data.instances_succeeded.to_string()),
            kv("fail", &ctx.data.instances_failed.to_string()),
            kv("rate", &format!("{:.1}%", rate * 100.0)),
            Line::raw(""),
            Line::from(vec![
                Span::styled("pass", Style::default().fg(colors::SUCCESS)),
                Span::raw(" "),
                Span::styled(pass, Style::default().fg(colors::SUCCESS)),
            ]),
            Line::from(vec![
                Span::styled("fail", Style::default().fg(colors::DANGER)),
                Span::raw(" "),
                Span::styled(fail, Style::default().fg(colors::DANGER)),
            ]),
            Line::raw(""),
        ];

        for (index, result) in ctx.data.instance_results.iter().take(4).enumerate() {
            let label = if result.status == "completed" {
                "PASS"
            } else {
                "FAIL"
            };
            let color = if result.status == "completed" {
                colors::SUCCESS
            } else {
                colors::DANGER
            };

            rows.push(Line::from(vec![
                Span::styled(
                    format!("{:02}", index + 1),
                    Style::default().fg(colors::MUTED),
                ),
                Span::raw(" "),
                Span::styled(
                    format!(" {label} "),
                    Style::default()
                        .fg(colors::BG)
                        .bg(color)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(" "),
                Span::styled(result.task_id.clone(), Style::default().fg(colors::TEXT)),
            ]));
        }

        rows.push(Line::raw(""));
        rows.push(Line::from(vec![
            Span::styled("signal", Style::default().fg(colors::MUTED)),
            Span::raw("  "),
            Span::styled(
                format!("{} resolves into evidence", hotspot.label),
                Style::default().fg(colors::TEXT),
            ),
        ]));

        frame.render_widget(
            Paragraph::new(Text::from(rows))
                .block(panel_block("Proof"))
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
                Span::styled("Route", Style::default().fg(colors::MUTED)),
                Span::raw("  "),
                Span::styled("GitHub", Style::default().fg(colors::TEXT)),
                Span::raw("  "),
                Span::styled("Blog", Style::default().fg(colors::TEXT)),
                Span::raw("  "),
                Span::styled("Contact", Style::default().fg(colors::TEXT)),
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

fn active_hotspot(elapsed: Duration) -> usize {
    ((elapsed.as_millis() / 1100) as usize) % HOTSPOTS.len()
}

fn contour_line(text: &'static str, marker: Option<usize>, active: bool) -> Line<'static> {
    let base = if active {
        Style::default()
            .fg(colors::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(colors::TEXT)
    };

    let mut spans = Vec::new();
    if let Some(marker_id) = marker {
        spans.push(Span::styled(
            format!("{marker_id}"),
            if active {
                Style::default()
                    .fg(colors::BG)
                    .bg(colors::ACCENT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(colors::MUTED)
            },
        ));
        spans.push(Span::raw(" "));
    }
    spans.push(Span::styled(text, base));
    Line::from(spans)
}

fn hotspot_chip(label: &'static str, active: bool) -> Span<'static> {
    if active {
        Span::styled(
            format!(" {label} "),
            Style::default()
                .fg(colors::BG)
                .bg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            format!(" {label} "),
            Style::default().fg(colors::MUTED).bg(colors::PANEL),
        )
    }
}

fn kv(label: &'static str, value: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:>12} "), Style::default().fg(colors::MUTED)),
        Span::styled(value.to_owned(), Style::default().fg(colors::TEXT)),
    ])
}

fn bar(ratio: f64, width: usize) -> String {
    let filled = (ratio.clamp(0.0, 1.0) * width as f64).round() as usize;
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

    fn success_rate_text(&self) -> String {
        format!("{:.1}% pass", self.success_rate() * 100.0)
    }
}

#[derive(Debug, Deserialize)]
struct HeroInstanceResult {
    task_id: String,
    status: String,
}

struct Hotspot {
    label: &'static str,
    caption: &'static str,
    symbols: &'static str,
    modules: &'static str,
    proof: &'static str,
    neighborhood: &'static str,
    trace: &'static str,
}

fn scanline(elapsed: Duration, width: usize) -> String {
    let phase = ((elapsed.as_millis() / 250) as usize) % width.max(1);
    let mut out = String::with_capacity(width);

    for idx in 0..width {
        if idx == phase {
            out.push('╳');
        } else if idx % 6 == 0 {
            out.push('·');
        } else {
            out.push('─');
        }
    }

    out
}
