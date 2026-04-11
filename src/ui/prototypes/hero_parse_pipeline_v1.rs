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
const STAGE_COUNT: usize = 5;

pub struct HeroParsePipelineV1 {
    hero: HeroSnapshot,
    header: HeaderPane,
    explainer: ExplainerPane,
    pipeline: PipelinePane,
    footer: FooterPane,
}

impl HeroParsePipelineV1 {
    pub fn new() -> Self {
        Self {
            hero: serde_json::from_str(HERO_JSON).expect("valid hero eval snapshot"),
            header: HeaderPane,
            explainer: ExplainerPane,
            pipeline: PipelinePane,
            footer: FooterPane,
        }
    }
}

impl Prototype for HeroParsePipelineV1 {
    fn name(&self) -> &'static str {
        "hero_parse_pipeline_v1"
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
        self.explainer
            .render_timed(frame, layout.explainer, &ctx, elapsed);
        self.pipeline
            .render_timed(frame, layout.pipeline, &ctx, elapsed);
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
            "explainer" => self.explainer.render_timed(frame, area, &ctx, elapsed),
            "pipeline" => self.pipeline.render_timed(frame, area, &ctx, elapsed),
            "footer" => self.footer.render_timed(frame, area, &ctx, elapsed),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown pane id: expected header, explainer, pipeline, footer",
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
    explainer: Rect,
    pipeline: Rect,
    footer: Rect,
}

impl PageLayout {
    fn new(inner: Rect) -> Self {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(7),
                Constraint::Min(15),
                Constraint::Length(3),
            ])
            .split(inner);

        Self {
            header: vertical[0],
            explainer: vertical[1],
            pipeline: vertical[2],
            footer: vertical[3],
        }
    }

    fn pane_rect(&self, pane_id: &str) -> Option<Rect> {
        match pane_id {
            "header" => Some(self.header),
            "explainer" => Some(self.explainer),
            "pipeline" => Some(self.pipeline),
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

struct ExplainerPane;

impl Pane<HeroSnapshot> for ExplainerPane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for ExplainerPane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        _ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let reveal = stage_progress(elapsed, 120, 1300);
        let text = Text::from(vec![
            reveal_line(
                "Ploke turns a repository into structured model context in a sequence an engineer can inspect end to end.",
                3,
                reveal,
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
                Style::default().fg(colors::MUTED),
            ),
            Line::raw(""),
            reveal_line(
                "Repository input becomes parsed structure, a code graph, grounded actions, and measurable eval output.",
                13,
                (reveal * 0.88).clamp(0.0, 1.0),
                Style::default().fg(colors::ACCENT),
                Style::default().fg(colors::MUTED),
            ),
        ]);

        frame.render_widget(
            Paragraph::new(text)
                .alignment(Alignment::Left)
                .wrap(Wrap { trim: true }),
            inset_rect(area, 2, 1),
        );
    }
}

struct PipelinePane;

impl Pane<HeroSnapshot> for PipelinePane {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, HeroSnapshot>) {
        self.render_timed(frame, area, ctx, ctx.elapsed);
    }
}

impl TimedPane<HeroSnapshot> for PipelinePane {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, HeroSnapshot>,
        elapsed: Duration,
    ) {
        let stages = pipeline_stages(ctx.data);
        let chunks = stage_columns(area);
        for (index, (stage, rect)) in stages.iter().zip(chunks.into_iter()).enumerate() {
            render_stage(
                frame,
                rect,
                stage,
                stage_progress(elapsed, 180 + index as u64 * 320, 1100),
            );
        }
    }
}

struct FooterPane;

impl Pane<HeroSnapshot> for FooterPane {
    fn render(&self, frame: &mut Frame, area: Rect, _ctx: &RenderContext<'_, HeroSnapshot>) {
        let footer = Line::from(vec![
            Span::styled("Concept:", Style::default().fg(colors::MUTED)),
            Span::raw(" "),
            Span::styled("parse_pipeline", Style::default().fg(colors::ACCENT)),
            Span::raw("   "),
            Span::styled("Audience:", Style::default().fg(colors::MUTED)),
            Span::raw(" "),
            Span::styled(
                "clear for non-experts, credible for terminal-native Rust developers",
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

#[derive(Clone)]
struct StageCard {
    title: &'static str,
    body: &'static str,
    footer: String,
}

fn pipeline_stages(data: &HeroSnapshot) -> [StageCard; STAGE_COUNT] {
    [
        StageCard {
            title: "01  Repository",
            body: "Rust source, modules, symbols, references, tests, and shape.",
            footer: "input surface".to_owned(),
        },
        StageCard {
            title: "02  Parse",
            body: "Native parsing turns raw files into syntax and semantic structure.",
            footer: "syntax -> meaning".to_owned(),
        },
        StageCard {
            title: "03  Code Graph",
            body: "Relationships become navigable context the model can traverse.",
            footer: "graph neighborhood".to_owned(),
        },
        StageCard {
            title: "04  Grounded Actions",
            body: "Model work stays tied to concrete symbols, edges, and auditable paths.",
            footer: "less guesswork".to_owned(),
        },
        StageCard {
            title: "05  Eval Results",
            body: "Output is tested against real tasks instead of being left as a claim.",
            footer: format!(
                "{}/{} solved  //  {:.1}%",
                data.instances_succeeded,
                data.instances_total,
                data.success_rate() * 100.0
            ),
        },
    ]
}

fn stage_columns(area: Rect) -> [Rect; STAGE_COUNT] {
    let constraints = [Constraint::Ratio(1, 5); STAGE_COUNT];
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(constraints)
        .split(area);

    [cols[0], cols[1], cols[2], cols[3], cols[4]]
}

fn render_stage(frame: &mut Frame, area: Rect, stage: &StageCard, progress: f32) {
    let widget_area = inset_rect(area, 0, 1);
    let block = panel_block(stage.title);
    let inner = block.inner(widget_area);
    frame.render_widget(block, widget_area);

    let arrow_progress = (progress * 1.12).clamp(0.0, 1.0);
    let text = Text::from(vec![
        reveal_line(
            stage.body,
            hash_seed(stage.title),
            progress,
            Style::default().fg(colors::TEXT),
            Style::default().fg(colors::MUTED),
        ),
        Line::raw(""),
        arrow_line(arrow_progress),
        Line::raw(""),
        reveal_line(
            &stage.footer,
            hash_seed(stage.body),
            (progress * 0.92).clamp(0.0, 1.0),
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
            Style::default().fg(colors::BORDER),
        ),
    ]);

    frame.render_widget(
        Paragraph::new(text)
            .alignment(Alignment::Left)
            .wrap(Wrap { trim: true }),
        inner,
    );
}

fn arrow_line(progress: f32) -> Line<'static> {
    let total = 9usize;
    let revealed = ((total as f32) * progress).round() as usize;
    let mut spans = Vec::with_capacity(total);
    for index in 0..total {
        let ch = if index >= revealed {
            '·'
        } else if index == total - 1 {
            '>'
        } else {
            '─'
        };
        let style = if index < revealed {
            Style::default().fg(colors::SUCCESS)
        } else {
            Style::default().fg(colors::BORDER)
        };
        spans.push(Span::styled(ch.to_string(), style));
    }
    Line::from(spans)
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
    let raw = if elapsed.as_millis() <= u128::from(delay_ms) {
        0.0
    } else {
        let progressed = elapsed.as_millis() - u128::from(delay_ms);
        (progressed as f32 / duration_ms as f32).clamp(0.0, 1.0)
    };
    0.42 + raw * 0.58
}

fn inset_rect(area: Rect, horizontal: u16, vertical: u16) -> Rect {
    Rect {
        x: area.x.saturating_add(horizontal),
        y: area.y.saturating_add(vertical),
        width: area.width.saturating_sub(horizontal.saturating_mul(2)),
        height: area.height.saturating_sub(vertical.saturating_mul(2)),
    }
}

fn hash_seed(text: &str) -> u64 {
    let mut state = 1469598103934665603_u64;
    for byte in text.bytes() {
        state ^= u64::from(byte);
        state = state.wrapping_mul(1099511628211);
    }
    state
}

fn noise_char(seed: u64, index: usize) -> String {
    const GLYPHS: &[u8] = b"@#$%&*+=:;?/|<>[]{}^~";
    let value = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add((index as u64).wrapping_mul(1442695040888963407));
    let glyph = GLYPHS[(value as usize) % GLYPHS.len()] as char;
    glyph.to_string()
}

#[derive(Clone, Debug, Deserialize)]
struct HeroSnapshot {
    instances_total: u64,
    instances_succeeded: u64,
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
