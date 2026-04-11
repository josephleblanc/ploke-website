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
    chrome::{colors, nav_chip, outer_shell_block},
    contracts::{Pane, Prototype, RenderContext, TimedPane},
};

const HERO_JSON: &str = include_str!("../../../data/evals/derived/hero.json");

pub struct HeroMinimalBlackBoxV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    statement: StatementPane,
    graph: GraphPane,
    links: LinksPane,
    footer: FooterPane,
}

impl HeroMinimalBlackBoxV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            statement: StatementPane,
            graph: GraphPane,
            links: LinksPane,
            footer: FooterPane,
        }
    }
}

impl Prototype for HeroMinimalBlackBoxV1 {
    fn name(&self) -> &'static str {
        "hero_minimal_black_box_v1"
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
        self.statement
            .render_timed(frame, layout.statement, &ctx, elapsed);
        self.graph.render_timed(frame, layout.graph, &ctx, elapsed);
        self.links.render_timed(frame, layout.links, &ctx, elapsed);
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
            "statement" => self.statement.render_timed(frame, area, &ctx, elapsed),
            "graph" => self.graph.render_timed(frame, area, &ctx, elapsed),
            "links" => self.links.render_timed(frame, area, &ctx, elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, elapsed),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown pane id: expected header, statement, graph, links, footer",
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
    statement: Rect,
    graph: Rect,
    links: Rect,
    footer: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(14),
                Constraint::Length(4),
                Constraint::Length(3),
            ])
            .split(inner);

        let hero = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(44), Constraint::Percentage(56)])
            .split(vertical[1]);

        Self {
            header: vertical[0],
            statement: hero[0],
            graph: hero[1],
            links: vertical[2],
            footer: vertical[3],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "statement" => Some(self.statement),
            "graph" => Some(self.graph),
            "links" => Some(self.links),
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

struct StatementPane;

impl Pane<HeroSnapshot> for StatementPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for StatementPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let reveal = stage_progress(elapsed, 120, 1400);
        let text = Text::from(vec![
            reveal_line(
                "Ploke gives an LLM the code graph instead of the fog.",
                7,
                reveal,
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
                Style::default().fg(colors::MUTED),
            ),
            Line::raw(""),
            reveal_line(
                "Rust-native. Terminal-native. Dual-licensed.",
                17,
                (reveal * 0.86).clamp(0.0, 1.0),
                Style::default().fg(colors::ACCENT),
                Style::default().fg(colors::MUTED),
            ),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .alignment(Alignment::Left)
                .wrap(Wrap { trim: true }),
            inset_rect(area, 2, 4),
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
        let resolve = stage_progress(elapsed, 180, 1700);
        let quiet = stage_progress(elapsed, 900, 1600);
        let proof = stage_progress(elapsed, 1200, 1300);
        let graph_area = inset_rect(area, 3, 2);
        let graph = Text::from(compose_graph_lines(
            graph_area.width,
            resolve,
            quiet,
            ctx.data.instances_succeeded,
            ctx.data.instances_failed,
            ctx.data.instances_total,
            proof,
        ));

        frame.render_widget(
            Paragraph::new(graph)
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: false }),
            graph_area,
        );
    }
}

struct LinksPane;

impl Pane<HeroSnapshot> for LinksPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for LinksPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let reveal = stage_progress(elapsed, 1000, 1400);
        let line = Line::from(vec![
            link_chip("GitHub", 31, reveal),
            Span::raw("   "),
            link_chip("Blog", 37, reveal * 0.92),
            Span::raw("   "),
            link_chip("Contact", 41, reveal * 0.84),
        ]);

        frame.render_widget(Paragraph::new(line).alignment(Alignment::Center), area);
    }
}

struct FooterPane;

impl Pane<HeroSnapshot> for FooterPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let footer = Line::from(vec![
            Span::styled("Concept:", Style::default().fg(colors::MUTED)),
            Span::raw(" "),
            Span::styled("minimal_black_box", Style::default().fg(colors::ACCENT)),
            Span::raw("   "),
            Span::styled("Proof:", Style::default().fg(colors::MUTED)),
            Span::raw(" "),
            Span::styled(
                "present, compressed, quiet",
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

fn compose_graph_lines(
    width: u16,
    resolve: f32,
    quiet: f32,
    success: u64,
    failure: u64,
    total: u64,
    proof: f32,
) -> Vec<Line<'static>> {
    let inner = width.max(34) as usize;
    let rows = [
        "           ●────────●           ",
        "          ╱          ╲          ",
        "      ●───●──────●────●───●     ",
        "          ╲      │     ╱        ",
        "           ●─────●────●         ",
    ];

    let mut lines = rows
        .iter()
        .enumerate()
        .map(|(row, base)| graph_row(base, inner, row as u64 * 11, resolve, quiet))
        .collect::<Vec<_>>();

    lines.push(Line::raw(""));
    lines.push(proof_line(success, failure, total, proof));
    lines
}

fn graph_row(base: &str, width: usize, seed: u64, resolve: f32, quiet: f32) -> Line<'static> {
    let padded = format!("{base:^width$}");
    let total = padded.chars().filter(|ch| *ch != ' ').count().max(1) as f32;
    let mut seen = 0.0_f32;
    let mut spans = Vec::with_capacity(padded.len());

    for (index, ch) in padded.chars().enumerate() {
        if ch == ' ' {
            spans.push(Span::raw(" "));
            continue;
        }

        seen += 1.0;
        let threshold = seen / total;
        if resolve >= threshold {
            let style = if ch == '●' {
                Style::default()
                    .fg(colors::ACCENT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(colors::TEXT)
            };
            spans.push(Span::styled(ch.to_string(), style));
        } else {
            let glyph = if quiet > threshold * 0.6 {
                "·".to_owned()
            } else {
                noise_char(seed, index)
            };
            spans.push(Span::styled(glyph, Style::default().fg(colors::BORDER)));
        }
    }

    Line::from(spans)
}

fn proof_line(success: u64, failure: u64, total: u64, proof: f32) -> Line<'static> {
    reveal_line(
        &format!(
            "{:.1}% success   //   {success}:{failure} solved   //   {total} runs",
            if total == 0 {
                0.0
            } else {
                success as f64 / total as f64 * 100.0
            }
        ),
        59,
        proof,
        Style::default().fg(colors::MUTED),
        Style::default().fg(colors::BORDER),
    )
}

fn link_chip(label: &str, seed: u64, progress: f32) -> Span<'static> {
    let clean = format!(" {label} ");
    let glyphs = clean
        .chars()
        .enumerate()
        .map(|(index, ch)| {
            if ch == ' ' {
                ' '
            } else {
                let threshold = (index as f32 + 1.0) / (clean.len() as f32 + 1.0);
                if progress >= threshold {
                    ch
                } else {
                    noise_char(seed, index).chars().next().unwrap_or('.')
                }
            }
        })
        .collect::<String>();

    Span::styled(
        glyphs,
        Style::default()
            .fg(colors::BG)
            .bg(colors::ACCENT)
            .add_modifier(Modifier::BOLD),
    )
}

fn reveal_line(
    clean: &str,
    seed: u64,
    progress: f32,
    clean_style: Style,
    noise_style: Style,
) -> Line<'static> {
    let total = clean.chars().filter(|ch| *ch != ' ').count().max(1) as f32;
    let mut seen = 0.0_f32;
    let mut spans = Vec::with_capacity(clean.len());

    for (index, ch) in clean.chars().enumerate() {
        if ch == ' ' {
            spans.push(Span::raw(" "));
            continue;
        }

        seen += 1.0;
        let threshold = seen / total;
        if progress >= threshold {
            spans.push(Span::styled(ch.to_string(), clean_style));
        } else {
            spans.push(Span::styled(noise_char(seed, index), noise_style));
        }
    }

    Line::from(spans)
}

fn stage_progress(elapsed: Duration, delay_ms: u64, duration_ms: u64) -> f32 {
    if elapsed.as_millis() <= u128::from(delay_ms) {
        return 0.0;
    }
    let progressed = elapsed.as_millis() - u128::from(delay_ms);
    (progressed as f32 / duration_ms as f32).clamp(0.0, 1.0)
}

fn inset_rect(area: Rect, horizontal: u16, vertical: u16) -> Rect {
    Rect {
        x: area.x.saturating_add(horizontal),
        y: area.y.saturating_add(vertical),
        width: area.width.saturating_sub(horizontal.saturating_mul(2)),
        height: area.height.saturating_sub(vertical.saturating_mul(2)),
    }
}

fn noise_char(seed: u64, index: usize) -> String {
    const GLYPHS: &[u8] = b"@#$%&*+=:;?/|<>[]{}^~";
    let value = seed
        .wrapping_mul(11400714819323198485)
        .wrapping_add((index as u64).wrapping_mul(1442695040888963407));
    let glyph = GLYPHS[(value as usize) % GLYPHS.len()] as char;
    glyph.to_string()
}

#[derive(Clone, Debug, Deserialize)]
struct HeroSnapshot {
    instances_total: u64,
    instances_succeeded: u64,
    instances_failed: u64,
}
