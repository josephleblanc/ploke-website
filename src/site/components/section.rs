use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Paragraph, Widget, Wrap},
};

use crate::{
    site::components::{
        annotation::{
            bind_graph, paint_routed, route_graph, Anchor, AnchorSide, AnnotationGraph,
            AnnotationItem, AnnotationLink, ConnectorStyle, RouteHint,
        },
        eval_playback::{DemoAnchor, DemoRenderInfo, EvalPlaybackRun},
        explanation_graph::{
            render_explanation_graph_section, render_explanation_summary, ExplanationGraphState,
        },
    },
    site::inspector::{self, InspectorHeader, InspectorPropertyRow},
    ui::chrome::colors,
};

#[derive(Clone, Copy)]
pub struct HomeSection {
    pub id: &'static str,
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub role: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DemoCopy {
    pub label: &'static str,
    pub body: &'static str,
    pub callouts: &'static [DemoCallout],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DemoCallout {
    pub anchor: DemoAnchor,
    pub title: &'static str,
    pub body: &'static str,
}

#[derive(Clone, Copy, Debug)]
struct DemoCalloutLayout {
    rect: Rect,
    anchor: Anchor,
    show_body: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct DemoNoteTuning {
    pub inset_dx: i16,
    pub y_offset: i16,
    pub width_delta: i16,
    pub hint: RouteHint,
}

impl DemoNoteTuning {
    pub const fn new(inset_dx: i16, y_offset: i16, width_delta: i16, hint: RouteHint) -> Self {
        Self {
            inset_dx,
            y_offset,
            width_delta,
            hint,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtaState {
    pub layout_variant: u16,
    pub copy_variant: u16,
    pub footer_variant: u16,
}

impl Default for CtaState {
    fn default() -> Self {
        Self {
            #[cfg(feature = "dev-ui")]
            layout_variant: 2,
            #[cfg(not(feature = "dev-ui"))]
            layout_variant: 0,
            #[cfg(feature = "dev-ui")]
            copy_variant: 2,
            #[cfg(not(feature = "dev-ui"))]
            copy_variant: 0,
            #[cfg(feature = "dev-ui")]
            footer_variant: 1,
            #[cfg(not(feature = "dev-ui"))]
            footer_variant: 0,
        }
    }
}

pub const DEMO_NOTE_TUNINGS_DEFAULT: [DemoNoteTuning; 3] = [
    DemoNoteTuning::new(0, 0, 0, RouteHint::HorizontalFirst),
    DemoNoteTuning::new(0, 3, 0, RouteHint::HorizontalFirst),
    DemoNoteTuning::new(0, 4, 0, RouteHint::HorizontalFirst),
];

pub const DEMO_CONNECTOR_STYLES: [ConnectorStyle; 4] = [
    ConnectorStyle::Box,
    ConnectorStyle::Dotted,
    ConnectorStyle::Threaded,
    ConnectorStyle::Ascii,
];

const CALLOUTS_CONTRAST: &[DemoCallout] = &[
    DemoCallout {
        anchor: DemoAnchor::Prompt,
        title: "Seed the prompt",
        body: "The run starts seeded, not empty. Dense + sparse retrieval gives the model a starting neighborhood before graph traversal begins.",
    },
    DemoCallout {
        anchor: DemoAnchor::Graph,
        title: "Expand through graph links",
        body: "Pull related definitions and neighbors into view, then follow explicit code structure instead of flat nearest chunks.",
    },
    DemoCallout {
        anchor: DemoAnchor::Verify,
        title: "Verify with bounded checks",
        body: "After the edit lands, run focused checks so the loop closes with bounded, legible verification.",
    },
];

const CALLOUTS_EFFICIENCY: &[DemoCallout] = &[
    DemoCallout {
        anchor: DemoAnchor::Prompt,
        title: "Seed before reading",
        body: "The agent still opens files, but code-item resolution shortens the path to the right symbol before broad reading starts.",
    },
    DemoCallout {
        anchor: DemoAnchor::Graph,
        title: "Context with fewer retries",
        body: "Graph-linked context reduces the usual loop of broad search, over-reading, and another broad search when the first guess misses.",
    },
    DemoCallout {
        anchor: DemoAnchor::Verify,
        title: "Checks stay focused",
        body: "The agent still validates in the normal way, but the earlier retrieval and edit steps are better informed before checks run.",
    },
];

const CALLOUTS_GRAPH: &[DemoCallout] = &[
    DemoCallout {
        anchor: DemoAnchor::Prompt,
        title: "Prompt with identity",
        body: "A symbol lookup carries item identity. It is different from searching for a token and hoping the right occurrence is nearby.",
    },
    DemoCallout {
        anchor: DemoAnchor::Graph,
        title: "Edges explain why this file",
        body: "Graph edges make the jump from one item to a related item explicit, which generic retrieval usually leaves implicit.",
    },
    DemoCallout {
        anchor: DemoAnchor::Verify,
        title: "The same job, different substrate",
        body: "The point is not a novel agent workflow. The point is a better codebase substrate for the workflow people already expect.",
    },
];

const CALLOUTS_PROOF: &[DemoCallout] = &[
    DemoCallout {
        anchor: DemoAnchor::Prompt,
        title: "Real eval seed",
        body: "The left rail is derived from the full raw artifact. The boxes on the right are an explanation layer, not synthetic events.",
    },
    DemoCallout {
        anchor: DemoAnchor::Graph,
        title: "Separate generic from Ploke-specific",
        body: "Reading files and running checks are generic. Code-item lookup, graph edges, and structured context are the differentiators.",
    },
    DemoCallout {
        anchor: DemoAnchor::Verify,
        title: "Keep raw and interpreted views linked",
        body: "A good demo should always let us compare the explanatory view to the underlying trace so the story stays honest.",
    },
];

pub const DEMO_COPY_OPTIONS: [DemoCopy; 4] = [
    DemoCopy {
        label: "contrast",
        body: "Same workflow, better substrate: structured code items and graph links replace grep-heavy guesswork.",
        callouts: CALLOUTS_CONTRAST,
    },
    DemoCopy {
        label: "efficiency",
        body: "The agent is still reading, editing, and checking, but Ploke shortens the path by resolving code structure first.",
        callouts: CALLOUTS_EFFICIENCY,
    },
    DemoCopy {
        label: "graph",
        body: "This run surfaces where graph context helps most: symbol resolution, neighbor expansion, and structure-aware edits.",
        callouts: CALLOUTS_GRAPH,
    },
    DemoCopy {
        label: "proof",
        body: "Watch the raw eval record, then compare which moments are generic agent behavior versus Ploke-specific graph assistance.",
        callouts: CALLOUTS_PROOF,
    },
];

pub fn demo_copy(index: u16) -> DemoCopy {
    DEMO_COPY_OPTIONS[index as usize % DEMO_COPY_OPTIONS.len()]
}

pub const HOME_SECTIONS: [HomeSection; 5] = [
    HomeSection {
        id: "hero",
        eyebrow: "01 / hero landing",
        title: "First screen: explain why Ploke exists.",
        role: "Immediate hook. One product promise. One proof cue. No dense panels yet.",
    },
    HomeSection {
        id: "demo",
        eyebrow: "02 / product demo",
        title: "Show the collaboration loop in motion.",
        role: "A short terminal-native interaction: ask, resolve code graph, answer with evidence.",
    },
    HomeSection {
        id: "explanation",
        eyebrow: "03 / explanation",
        title: "Retrieve code through structure, not guesswork.",
        role: "Rust-native parsing and graph-guided retrieval keep context tighter, more relevant, and easier to trust on real codebases.",
    },
    HomeSection {
        id: "evals",
        eyebrow: "04 / evals",
        title: "Put the proof where the reader can audit it.",
        role: "Success/failure bars, selected instances, model/provider/batch labels, and links to details.",
    },
    HomeSection {
        id: "cta",
        eyebrow: "05 / call to action",
        title: "Choose the next step.",
        role: "Source, notes, or direct contact.",
    },
];

pub fn render_section(
    buffer: &mut Buffer,
    area: Rect,
    section: HomeSection,
    has_next: bool,
    explanation_state: &ExplanationGraphState,
    cta_state: &CtaState,
) {
    if area.width < 8 || area.height < 6 {
        return;
    }

    if section.id == "explanation" {
        render_explanation_section(buffer, area, section, has_next, explanation_state);
        return;
    }

    if section.id == "cta" {
        render_cta_section(buffer, area, section, has_next, cta_state);
        return;
    }

    let top_margin = area.height.saturating_sub(12) / 2;
    let content = Rect::new(
        area.x.saturating_add(6),
        area.y.saturating_add(top_margin),
        area.width.saturating_sub(12),
        area.height.saturating_sub(top_margin).min(12),
    );

    Paragraph::new(Text::from(vec![
        Line::from(vec![Span::styled(
            section.eyebrow,
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::raw(""),
        Line::raw(""),
        Line::from(vec![Span::styled(
            section.title,
            Style::default()
                .fg(colors::TEXT)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::raw(""),
        Line::from(vec![Span::styled(
            section.role,
            Style::default().fg(colors::MUTED),
        )]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("placeholder", Style::default().fg(colors::MUTED)),
            Span::styled(
                "  content intentionally omitted",
                Style::default().fg(colors::TEXT),
            ),
        ]),
    ]))
    .wrap(Wrap { trim: true })
    .render(content, buffer);

    if has_next {
        let y = area.y.saturating_add(area.height.saturating_sub(2));
        let line = ".".repeat(area.width as usize);
        Paragraph::new(Line::from(Span::styled(
            line,
            Style::default().fg(colors::BORDER),
        )))
        .render(Rect::new(area.x, y, area.width, 1), buffer);
    }
}

#[derive(Clone, Copy)]
struct CtaRoute {
    label: &'static str,
    title: &'static str,
    body: &'static str,
    action: &'static str,
}

#[derive(Clone, Copy)]
struct CtaCopySet {
    kicker: &'static str,
    routes: [CtaRoute; 3],
}

const CTA_COPY_SETS: [CtaCopySet; 3] = [
    CtaCopySet {
        kicker: "Pick one path.",
        routes: [
            CtaRoute {
                label: "github",
                title: "Repo",
                body: "Code, issues, state.",
                action: "browse source",
            },
            CtaRoute {
                label: "blog",
                title: "Notes",
                body: "Design, tradeoffs.",
                action: "read notes",
            },
            CtaRoute {
                label: "contact",
                title: "Contact",
                body: "Licensing, fit.",
                action: "start contact",
            },
        ],
    },
    CtaCopySet {
        kicker: "Source, notes, terms.",
        routes: [
            CtaRoute {
                label: "github",
                title: "Implementation",
                body: "Source and issue trail.",
                action: "inspect the repo",
            },
            CtaRoute {
                label: "blog",
                title: "Rationale",
                body: "Why the graph exists.",
                action: "read rationale",
            },
            CtaRoute {
                label: "contact",
                title: "Terms",
                body: "Commercial use.",
                action: "talk terms",
            },
        ],
    },
    CtaCopySet {
        kicker: "Open source first.",
        routes: [
            CtaRoute {
                label: "github",
                title: "Source",
                body: "Judge the code directly.",
                action: "read source",
            },
            CtaRoute {
                label: "blog",
                title: "Story",
                body: "Read the why.",
                action: "read story",
            },
            CtaRoute {
                label: "contact",
                title: "Business",
                body: "Pricing or fit?",
                action: "contact",
            },
        ],
    },
];

const CTA_CLOSING_CLAIM: [&str; 3] = [
    "Ploke is open source first.",
    "Start by judging the code and the reasoning directly.",
    "Licensing and contact details should stay easy to find without turning the close into a sales panel.",
];

fn render_cta_section(
    buffer: &mut Buffer,
    area: Rect,
    section: HomeSection,
    has_next: bool,
    state: &CtaState,
) {
    let content_inset_x = if area.width < 96 { 2 } else { 4 };
    let content_inset_y = 2;
    let content = Rect::new(
        area.x.saturating_add(content_inset_x),
        area.y.saturating_add(content_inset_y),
        area.width.saturating_sub(content_inset_x.saturating_mul(2)),
        area.height
            .saturating_sub(content_inset_y.saturating_add(3)),
    );

    let stacked = content.width < 108;
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(if stacked { 8 } else { 7 }),
            Constraint::Length(if stacked { 6 } else { 5 }),
            Constraint::Length(if stacked { 16 } else { 8 }),
            Constraint::Length(2),
        ])
        .split(content);

    render_cta_intro(buffer, vertical[0], section, cta_copy_set(state).kicker);
    render_cta_claim(buffer, vertical[1]);
    match cta_layout_variant(state) {
        1 => render_cta_rail_layout(buffer, vertical[2], state),
        2 => render_cta_launcher_layout(buffer, vertical[2], state),
        _ => render_cta_menu_layout(buffer, vertical[2], state),
    }
    render_cta_footer(buffer, vertical[3], state.footer_variant);

    if has_next {
        let y = area.y.saturating_add(area.height.saturating_sub(2));
        let line = ".".repeat(area.width as usize);
        Paragraph::new(Line::from(Span::styled(
            line,
            Style::default().fg(colors::BORDER),
        )))
        .render(Rect::new(area.x, y, area.width, 1), buffer);
    }
}

fn render_cta_intro(buffer: &mut Buffer, area: Rect, section: HomeSection, _kicker: &str) {
    Paragraph::new(Text::from(vec![
        Line::from(vec![Span::styled(
            section.eyebrow,
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::raw(""),
        Line::from(vec![Span::styled(
            section.title,
            Style::default()
                .fg(colors::TEXT)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            section.role,
            Style::default().fg(colors::MUTED),
        )]),
    ]))
    .wrap(Wrap { trim: true })
    .render(area, buffer);
}

fn render_cta_menu_layout(buffer: &mut Buffer, area: Rect, state: &CtaState) {
    let routes = &cta_copy_set(state).routes;
    if area.width >= 108 {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(33),
                Constraint::Percentage(33),
                Constraint::Percentage(34),
            ])
            .split(area);
        for (route, col) in routes.iter().zip(cols.iter()) {
            render_cta_menu_item(buffer, inset_rect(*col, 1, 0), *route);
        }
    } else {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(4),
                Constraint::Length(4),
                Constraint::Length(4),
            ])
            .split(area);
        for (route, row) in routes.iter().zip(rows.iter()) {
            render_cta_menu_item(buffer, *row, *route);
        }
    }
}

fn render_cta_rail_layout(buffer: &mut Buffer, area: Rect, state: &CtaState) {
    let routes = &cta_copy_set(state).routes;
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Length(5),
            Constraint::Length(5),
        ])
        .split(area);

    for (route, row) in routes.iter().zip(rows.iter()) {
        render_cta_rail_item(buffer, *row, *route);
    }
}

fn render_cta_launcher_layout(buffer: &mut Buffer, area: Rect, state: &CtaState) {
    render_cta_launcher_family(buffer, area, state, "$");
}

fn render_cta_launcher_family(buffer: &mut Buffer, area: Rect, state: &CtaState, marker: &str) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6),
            Constraint::Length(2),
            Constraint::Length(2),
        ])
        .split(area);
    let routes = &cta_copy_set(state).routes;
    render_cta_primary_launcher_item(buffer, rows[0], routes[0], marker);
    render_cta_launcher_tail(buffer, rows[1], routes[1]);
    render_cta_launcher_tail(buffer, rows[2], routes[2]);
}

fn render_cta_menu_item(buffer: &mut Buffer, area: Rect, route: CtaRoute) {
    if area.width < 18 || area.height < 2 {
        return;
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(2)])
        .split(inset_rect(area, 1, 0));

    Paragraph::new(Text::from(vec![Line::from(vec![
        Span::styled("> ", Style::default().fg(colors::ACCENT)),
        Span::styled(route.label, Style::default().fg(colors::ACCENT)),
        Span::styled("  ", Style::default().fg(colors::TEXT)),
        Span::styled(route.title, Style::default().fg(colors::TEXT)),
        Span::styled("  ", Style::default().fg(colors::MUTED)),
        Span::styled(route.action, Style::default().fg(colors::MUTED)),
    ])]))
    .wrap(Wrap { trim: true })
    .render(rows[0], buffer);

    Paragraph::new(Text::from(vec![Line::from(Span::styled(
        route.body,
        Style::default().fg(colors::MUTED),
    ))]))
    .wrap(Wrap { trim: true })
    .render(rows[1], buffer);
}

fn render_cta_rail_item(buffer: &mut Buffer, area: Rect, route: CtaRoute) {
    if area.width < 24 || area.height < 3 {
        return;
    }

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(14), Constraint::Min(16)])
        .split(inset_rect(area, 1, 0));

    Paragraph::new(Text::from(vec![
        Line::from(vec![
            Span::styled("| ", Style::default().fg(colors::ACCENT)),
            Span::styled(route.label, Style::default().fg(colors::ACCENT)),
        ]),
        Line::from(Span::styled(route.title, Style::default().fg(colors::TEXT))),
    ]))
    .wrap(Wrap { trim: true })
    .render(cols[0], buffer);

    Paragraph::new(Text::from(vec![
        Line::from(Span::styled(route.body, Style::default().fg(colors::TEXT))),
        Line::from(Span::styled(
            route.action,
            Style::default().fg(colors::MUTED),
        )),
    ]))
    .wrap(Wrap { trim: true })
    .render(cols[1], buffer);
}

fn render_cta_primary_launcher_item(
    buffer: &mut Buffer,
    area: Rect,
    route: CtaRoute,
    marker: &str,
) {
    if area.width < 18 || area.height < 3 {
        return;
    }

    Paragraph::new(Text::from(vec![
        Line::from(vec![
            Span::styled(format!("{marker} "), Style::default().fg(colors::ACCENT)),
            Span::styled(route.label, Style::default().fg(colors::ACCENT)),
            Span::styled("  ", Style::default().fg(colors::TEXT)),
            Span::styled(route.title, Style::default().fg(colors::TEXT)),
        ]),
        Line::from(Span::styled(route.body, Style::default().fg(colors::MUTED))),
        Line::from(Span::styled(
            route.action,
            Style::default().fg(colors::TEXT),
        )),
    ]))
    .wrap(Wrap { trim: true })
    .render(inset_rect(area, 1, 0), buffer);
}

fn render_cta_launcher_tail(buffer: &mut Buffer, area: Rect, route: CtaRoute) {
    if area.width < 18 || area.height < 1 {
        return;
    }

    Paragraph::new(Text::from(vec![Line::from(vec![
        Span::styled("$ ", Style::default().fg(colors::MUTED)),
        Span::styled(route.label, Style::default().fg(colors::TEXT)),
        Span::styled(" ", Style::default().fg(colors::MUTED)),
        Span::styled(route.action, Style::default().fg(colors::MUTED)),
    ])]))
    .wrap(Wrap { trim: true })
    .render(inset_rect(area, 1, 0), buffer);
}

fn render_cta_footer(buffer: &mut Buffer, area: Rect, footer_variant: u16) {
    if area.width < 24 || area.height < 2 {
        return;
    }

    let lines = match footer_variant % 3 {
        1 => vec![Line::from(Span::styled(
            "Commercial licensing is available when you need it.",
            Style::default().fg(colors::MUTED),
        ))],
        2 => vec![Line::from(Span::styled(
            "Open source by default. Reach out if you need a different path.",
            Style::default().fg(colors::MUTED),
        ))],
        _ => vec![
            Line::from(vec![
                Span::styled(
                    "license ",
                    Style::default()
                        .fg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "GPL-3.0 for the repo. Contact is available for licensing questions.",
                    Style::default().fg(colors::MUTED),
                ),
            ]),
        ],
    };

    Paragraph::new(Text::from(lines))
        .wrap(Wrap { trim: true })
        .render(area, buffer);
}

fn render_cta_claim(buffer: &mut Buffer, area: Rect) {
    if area.width < 24 || area.height < 3 {
        return;
    }

    let lines = CTA_CLOSING_CLAIM
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let style = if index == 0 {
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(colors::MUTED)
            };
            Line::from(Span::styled(*line, style))
        })
        .collect::<Vec<_>>();

    Paragraph::new(Text::from(lines))
        .wrap(Wrap { trim: true })
        .render(area, buffer);
}

fn cta_layout_variant(state: &CtaState) -> u16 {
    state.layout_variant % 3
}

fn cta_copy_set(state: &CtaState) -> CtaCopySet {
    CTA_COPY_SETS[state.copy_variant as usize % CTA_COPY_SETS.len()]
}

#[derive(Clone, Copy)]
struct ExplanationSectionLayout {
    intro: Rect,
    summary: Rect,
    graph: Rect,
}

fn explanation_content_rect(area: Rect) -> Rect {
    let content_inset_x = if area.width < 96 { 2 } else { 4 };
    let content_inset_y = 2;
    Rect::new(
        area.x.saturating_add(content_inset_x),
        area.y.saturating_add(content_inset_y),
        area.width.saturating_sub(content_inset_x.saturating_mul(2)),
        area.height
            .saturating_sub(content_inset_y.saturating_add(3)),
    )
}

fn explanation_intro_height(content_width: u16) -> u16 {
    if content_width < 110 { 10 } else { 8 }
}

fn measure_explanation_layout(area: Rect) -> Option<ExplanationSectionLayout> {
    if area.width < 8 || area.height < 6 {
        return None;
    }

    let content = explanation_content_rect(area);
    if content.width == 0 || content.height == 0 {
        return None;
    }

    let stacked = content.width < 110;
    let intro_height = explanation_intro_height(content.width).min(content.height);
    let intro = Rect::new(content.x, content.y, content.width, intro_height);

    let lower_y = intro.y.saturating_add(intro.height);
    let lower_height = content.height.saturating_sub(intro.height);
    let lower_area = Rect::new(content.x, lower_y, content.width, lower_height);
    let lower = explanation_lower_layout(lower_area, stacked);
    if lower.len() < 2 {
        return None;
    }

    if stacked {
        return Some(ExplanationSectionLayout {
            intro,
            summary: lower[0],
            graph: lower[1],
        });
    }

    let summary_height = explanation_summary_height(lower[0]).min(lower[0].height);
    let graph_height = explanation_graph_frame_height(lower[1], summary_height);
    Some(ExplanationSectionLayout {
        intro,
        summary: Rect::new(lower[0].x, lower[0].y, lower[0].width, summary_height),
        graph: Rect::new(lower[1].x, lower[1].y, lower[1].width, graph_height),
    })
}

pub fn measured_explanation_section_height(area: Rect) -> u16 {
    if area.width < 8 {
        return area.height;
    }

    let content = explanation_content_rect(area);
    let intro_height = explanation_intro_height(content.width);
    let stacked = content.width < 110;

    let lower_height = if stacked {
        20
    } else {
        let summary_height = explanation_summary_height(Rect::new(0, 0, content.width, u16::MAX));
        explanation_graph_frame_height(Rect::new(0, 0, content.width, u16::MAX), summary_height)
    };

    5u16.saturating_add(intro_height).saturating_add(lower_height)
}

fn render_explanation_section(
    buffer: &mut Buffer,
    area: Rect,
    section: HomeSection,
    has_next: bool,
    explanation_state: &ExplanationGraphState,
) {
    let Some(layout) = measure_explanation_layout(area) else {
        return;
    };

    Paragraph::new(Text::from(vec![
        Line::from(vec![Span::styled(
            section.eyebrow,
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::raw(""),
        Line::from(vec![Span::styled(
            section.title,
            Style::default()
                .fg(colors::TEXT)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            section.role,
            Style::default().fg(colors::MUTED),
        )]),
    ]))
    .wrap(Wrap { trim: true })
    .render(layout.intro, buffer);

    render_explanation_summary(buffer, layout.summary, explanation_state);
    render_explanation_graph_section(buffer, layout.graph, explanation_state);

    if has_next {
        let y = area.y.saturating_add(area.height.saturating_sub(2));
        let line = ".".repeat(area.width as usize);
        Paragraph::new(Line::from(Span::styled(
            line,
            Style::default().fg(colors::BORDER),
        )))
        .render(Rect::new(area.x, y, area.width, 1), buffer);
    }
}

pub fn explanation_graph_area(area: Rect) -> Option<Rect> {
    measure_explanation_layout(area).map(|layout| layout.graph)
}

fn explanation_lower_layout(area: Rect, stacked: bool) -> Vec<Rect> {
    if stacked {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(10), Constraint::Min(10)])
            .split(area)
            .to_vec()
    } else {
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(43), Constraint::Percentage(57)])
            .split(area)
            .to_vec()
    }
}

fn explanation_summary_height(area: Rect) -> u16 {
    let top_height = 5;
    let section_height = if area.width < 44 { 6 } else { 5 };
    let total = top_height + section_height * 5;
    total.min(area.height)
}

fn explanation_graph_frame_height(area: Rect, summary_height: u16) -> u16 {
    let padded = summary_height.saturating_add(2);
    if area.height <= 18 {
        area.height
    } else {
        padded.clamp(18, area.height)
    }
}

pub fn render_demo_section(
    buffer: &mut Buffer,
    area: Rect,
    section: HomeSection,
    playback: &EvalPlaybackRun,
    copy_index: u16,
    connector_style: ConnectorStyle,
    playback_index: usize,
    note_tunings: &[DemoNoteTuning],
    has_next: bool,
) {
    if area.width < 8 || area.height < 6 {
        return;
    }

    let copy = demo_copy(copy_index);
    let content_inset_x = if area.width < 96 { 2 } else { 4 };
    let content_inset_y = 2;
    let content = Rect::new(
        area.x.saturating_add(content_inset_x),
        area.y.saturating_add(content_inset_y),
        area.width.saturating_sub(content_inset_x.saturating_mul(2)),
        area.height
            .saturating_sub(content_inset_y.saturating_add(3)),
    );
    let stacked_layout = content.width < 96;
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(if stacked_layout { 8 } else { 7 }),
            Constraint::Min(12),
        ])
        .split(content);
    let lower_band = if stacked_layout {
        layout[1]
    } else {
        let target_height = layout[1].height.min(40);
        Rect::new(layout[1].x, layout[1].y, layout[1].width, target_height)
    };
    let (playback_rect, connector_rect, notes_rect) = if stacked_layout {
        let lower = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage(40),
                Constraint::Length(1),
                Constraint::Percentage(59),
            ])
            .split(lower_band);
        (lower[0], Rect::new(0, 0, 0, 0), lower[2])
    } else {
        let lower = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(52),
                Constraint::Length(5),
                Constraint::Percentage(38),
            ])
            .split(lower_band);
        (inset_rect(lower[0], 1, 1), lower[1], lower[2])
    };

    Paragraph::new(Text::from(vec![
        Line::from(vec![Span::styled(
            section.eyebrow,
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::raw(""),
        Line::from(vec![Span::styled(
            section.title,
            Style::default()
                .fg(colors::TEXT)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            section.role,
            Style::default().fg(colors::MUTED),
        )]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("copy ", Style::default().fg(colors::ACCENT)),
            Span::styled(
                format!("[{}] ", copy.label),
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(copy.body, Style::default().fg(colors::TEXT)),
        ]),
    ]))
    .wrap(Wrap { trim: true })
    .render(layout[0], buffer);

    let demo_info = playback.render_demo(buffer, playback_rect, playback_index);
    render_demo_callouts(buffer, notes_rect, copy.callouts, note_tunings, &demo_info);
    if !stacked_layout {
        render_demo_connectors(
            buffer,
            connector_rect,
            playback_rect,
            notes_rect,
            copy.callouts,
            note_tunings,
            &demo_info,
            connector_style,
        );
    }

    if has_next {
        let y = area.y.saturating_add(area.height.saturating_sub(2));
        let line = ".".repeat(area.width as usize);
        Paragraph::new(Line::from(Span::styled(
            line,
            Style::default().fg(colors::BORDER),
        )))
        .render(Rect::new(area.x, y, area.width, 1), buffer);
    }
}

fn render_demo_callouts(
    buffer: &mut Buffer,
    area: Rect,
    callouts: &[DemoCallout],
    note_tunings: &[DemoNoteTuning],
    demo_info: &DemoRenderInfo,
) {
    if area.width < 24 || area.height < 8 {
        return;
    }

    let focus_anchor = demo_info.anchors.last().map(|(anchor, _, _)| *anchor);
    let layouts = demo_callout_layouts(area, callouts, note_tunings, focus_anchor);
    for (callout, layout) in callouts.iter().zip(layouts.iter()) {
        let rect = layout.rect;
        let active = demo_info.is_active(callout.anchor);
        let title_style = if active {
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(colors::MUTED)
        };
        let body_style = if active {
            Style::default().fg(colors::TEXT)
        } else {
            Style::default().fg(colors::MUTED)
        };
        let mut lines = vec![Line::from(Span::styled(callout.title, title_style))];
        if layout.show_body {
            lines.extend(
                callout
                    .body
                    .split('\n')
                    .map(|line| Line::from(Span::styled(line, body_style))),
            );
        }
        let block = Block::bordered()
            .border_style(Style::default().fg(if active {
                colors::ACCENT
            } else {
                colors::BORDER
            }))
            .style(Style::default().bg(colors::PANEL));
        let inner = block.inner(rect);
        block.render(rect, buffer);
        Paragraph::new(Text::from(lines))
            .wrap(Wrap { trim: true })
            .render(demo_callout_text_rect(inner), buffer);
    }
}

fn render_demo_connectors(
    buffer: &mut Buffer,
    area: Rect,
    playback_rect: Rect,
    notes_rect: Rect,
    callouts: &[DemoCallout],
    note_tunings: &[DemoNoteTuning],
    demo_info: &DemoRenderInfo,
    style: ConnectorStyle,
) {
    if area.width < 3 || area.height < 3 {
        return;
    }

    let focus_anchor = demo_info.anchors.last().map(|(anchor, _, _)| *anchor);
    let layouts = demo_callout_layouts(notes_rect, callouts, note_tunings, focus_anchor);
    let mut items = Vec::with_capacity(layouts.len());
    for (index, layout) in layouts.iter().enumerate() {
        items.push(AnnotationItem {
            id: index,
            rect: layout.rect,
        });
    }

    #[derive(Clone, Copy)]
    enum DemoTarget {
        Playback(DemoAnchor),
        Note(usize),
    }

    let mut links = Vec::new();
    for (index, callout) in callouts.iter().enumerate() {
        if demo_info.anchor_point(callout.anchor).is_some() {
            links.push(AnnotationLink {
                from: DemoTarget::Playback(callout.anchor),
                to: DemoTarget::Note(index),
                hint: note_tunings
                    .get(index)
                    .map(|tuning| tuning.hint)
                    .unwrap_or(RouteHint::HorizontalFirst),
                style,
                active: demo_info.is_active(callout.anchor),
                priority: index as u16,
            });
        }
    }

    let graph = AnnotationGraph {
        items,
        links,
        blocked: layouts.iter().map(|layout| layout.rect).collect(),
    };
    let bound = bind_graph(&graph, |target, _items| match *target {
        DemoTarget::Playback(anchor) => demo_info.anchor_point(anchor).map(|(x, y)| Anchor {
            x,
            y,
            side: AnchorSide::Right,
        }),
        DemoTarget::Note(index) => layouts.get(index).map(|layout| layout.anchor),
    });
    let mut surface = area;
    surface.x = playback_rect
        .x
        .saturating_add(playback_rect.width.saturating_sub(1));
    surface.width = notes_rect
        .x
        .saturating_add(notes_rect.width)
        .saturating_sub(surface.x);
    let routed = route_graph(surface, &bound);
    paint_routed(buffer, &routed);
}

fn demo_callout_layouts(
    area: Rect,
    callouts: &[DemoCallout],
    note_tunings: &[DemoNoteTuning],
    focus_anchor: Option<DemoAnchor>,
) -> Vec<DemoCalloutLayout> {
    let count = callouts.len();
    if count == 0 || area.width < 20 || area.height < 8 {
        return Vec::new();
    }

    let full = demo_callout_layout_attempt(area, callouts, note_tunings, false, 2, focus_anchor);
    if demo_callout_layout_fits(area, &full) {
        return full;
    }

    let compact = demo_callout_layout_attempt(area, callouts, note_tunings, true, 0, focus_anchor);
    if demo_callout_layout_fits(area, &compact) {
        return compact;
    }

    demo_callout_layout_attempt(area, callouts, note_tunings, true, 0, None)
}

fn demo_callout_layout_attempt(
    area: Rect,
    callouts: &[DemoCallout],
    note_tunings: &[DemoNoteTuning],
    single_column: bool,
    gap: u16,
    focus_anchor: Option<DemoAnchor>,
) -> Vec<DemoCalloutLayout> {
    let (_, base_width, max_inset) = demo_callout_width_policy(area);
    let inset_pattern = [4_u16, 0_u16, 6_u16];
    let mut box_heights = Vec::with_capacity(callouts.len());
    let mut show_body = Vec::with_capacity(callouts.len());
    let mut total_height = 0u16;

    for (index, callout) in callouts.iter().enumerate() {
        let tuning = note_tunings
            .get(index)
            .copied()
            .unwrap_or(DEMO_NOTE_TUNINGS_DEFAULT[index % DEMO_NOTE_TUNINGS_DEFAULT.len()]);
        let width = demo_callout_width(area, single_column, base_width, tuning);
        let display_body = focus_anchor.is_some_and(|anchor| anchor == callout.anchor);
        let height = demo_callout_height(*callout, width, display_body);
        show_body.push(display_body);
        box_heights.push(height);
        total_height = total_height.saturating_add(height);
    }

    total_height = total_height.saturating_add(callouts.len().saturating_sub(1) as u16 * gap);
    let top_inset = area.height.saturating_sub(total_height) / 2;

    let mut layouts = Vec::with_capacity(callouts.len());
    let mut cursor_y = area.y.saturating_add(top_inset);
    for index in 0..callouts.len() {
        let tuning = note_tunings
            .get(index)
            .copied()
            .unwrap_or(DEMO_NOTE_TUNINGS_DEFAULT[index % DEMO_NOTE_TUNINGS_DEFAULT.len()]);
        let box_height = box_heights[index];
        let width = demo_callout_width(area, single_column, base_width, tuning);
        let inset = if single_column {
            0
        } else {
            (inset_pattern[index % inset_pattern.len()] as i16 + tuning.inset_dx)
                .clamp(0, max_inset as i16) as u16
        };
        let y = cursor_y;
        let rect = Rect::new(area.x.saturating_add(inset), y, width, box_height);
        layouts.push(DemoCalloutLayout {
            rect,
            anchor: Anchor::rect_edge(rect, AnchorSide::Left).offset(1, 0),
            show_body: show_body[index],
        });
        cursor_y = cursor_y.saturating_add(box_height).saturating_add(gap);
    }

    layouts
}

fn demo_callout_layout_fits(area: Rect, layouts: &[DemoCalloutLayout]) -> bool {
    let max_x = area.x.saturating_add(area.width);
    let max_y = area.y.saturating_add(area.height);
    layouts.iter().all(|layout| {
        layout.rect.x >= area.x
            && layout.rect.y >= area.y
            && layout.rect.x.saturating_add(layout.rect.width) <= max_x
            && layout.rect.y.saturating_add(layout.rect.height) <= max_y
    })
}

fn demo_callout_width_policy(area: Rect) -> (bool, u16, u16) {
    let min_width = demo_callout_min_width();
    if area.width <= min_width.saturating_add(6) {
        return (true, area.width, 0);
    }

    let stagger_budget = 6;
    let bounded_width = area.width.saturating_sub(stagger_budget);
    let base_width = bounded_width.clamp(min_width, 38);
    let max_inset = area.width.saturating_sub(base_width);
    (false, base_width, max_inset)
}

fn demo_callout_width(area: Rect, single_column: bool, base_width: u16, tuning: DemoNoteTuning) -> u16 {
    if single_column {
        area.width
    } else {
        (base_width as i16 + tuning.width_delta).clamp(
            demo_callout_min_width() as i16,
            area.width as i16,
        ) as u16
    }
}

fn demo_callout_min_width() -> u16 {
    demo_callout_inner_left_lane().saturating_add(demo_callout_inner_right_gutter()) + 24 + 2
}

fn demo_callout_height(callout: DemoCallout, width: u16, show_body: bool) -> u16 {
    let inner = Block::bordered().inner(Rect::new(0, 0, width, u16::MAX));
    let text_rect = demo_callout_text_rect(inner);
    let text_width = text_rect.width.max(1) as usize;
    let title_lines = wrapped_text_lines(callout.title, text_width);
    let body_lines = if show_body {
        callout
            .body
            .split('\n')
            .map(|line| wrapped_text_lines(line, text_width))
            .sum::<u16>()
    } else {
        0
    };
    let text_height = title_lines.saturating_add(body_lines.max(1));
    text_height.saturating_add(2).max(7)
}

fn demo_callout_text_rect(inner: Rect) -> Rect {
    let left_lane = inner.width.min(demo_callout_inner_left_lane());
    let right_gutter = inner
        .width
        .saturating_sub(left_lane)
        .min(demo_callout_inner_right_gutter());
    Rect::new(
        inner.x.saturating_add(left_lane),
        inner.y,
        inner.width.saturating_sub(left_lane.saturating_add(right_gutter)),
        inner.height,
    )
}

fn demo_callout_inner_left_lane() -> u16 {
    3
}

fn demo_callout_inner_right_gutter() -> u16 {
    1
}

fn inset_rect(area: Rect, x: u16, y: u16) -> Rect {
    let horizontal = x.saturating_mul(2);
    let vertical = y.saturating_mul(2);
    Rect::new(
        area.x.saturating_add(x),
        area.y.saturating_add(y),
        area.width.saturating_sub(horizontal),
        area.height.saturating_sub(vertical),
    )
}

fn wrapped_text_lines(text: &str, width: usize) -> u16 {
    if width == 0 {
        return 0;
    }

    let mut lines = 0u16;
    for raw in text.split('\n') {
        let mut current_len = None::<usize>;
        for word in raw.split_whitespace() {
            let word_len = word.chars().count();
            match current_len {
                None => {
                    current_len = Some(word_len);
                }
                Some(line_len) if line_len + 1 + word_len <= width => {
                    current_len = Some(line_len + 1 + word_len);
                }
                Some(_) => {
                    lines = lines.saturating_add(1);
                    current_len = Some(word_len);
                }
            }
        }

        if current_len.is_some() || raw.is_empty() {
            lines = lines.saturating_add(1);
        } else {
            lines = lines.saturating_add(1);
        }
    }

    lines
}

pub fn render_demo_inspector(
    frame: &mut ratatui::Frame,
    area: Rect,
    selected_property: usize,
    copy_index: u16,
    connector_style_index: u16,
    playback_index: usize,
    playback_total: usize,
    note_index: u16,
    note_tuning: DemoNoteTuning,
) {
    let option = demo_copy(copy_index);
    let properties = vec![
        InspectorPropertyRow {
            label: "copy",
            value: copy_index.to_string(),
            detail: Some(format!(
                "[0..{}] {}",
                DEMO_COPY_OPTIONS.len() - 1,
                option.label
            )),
        },
        InspectorPropertyRow {
            label: "line",
            value: connector_style_index.to_string(),
            detail: Some(format!(
                "[0..{}] {}",
                DEMO_CONNECTOR_STYLES.len() - 1,
                DEMO_CONNECTOR_STYLES[connector_style_index as usize % DEMO_CONNECTOR_STYLES.len()]
                    .label()
            )),
        },
        InspectorPropertyRow {
            label: "note",
            value: note_index.to_string(),
            detail: Some(String::from("[0..2] selected note")),
        },
        InspectorPropertyRow {
            label: "x",
            value: note_tuning.inset_dx.to_string(),
            detail: Some(String::from("horizontal inset delta")),
        },
        InspectorPropertyRow {
            label: "y",
            value: note_tuning.y_offset.to_string(),
            detail: Some(String::from("vertical offset delta")),
        },
        InspectorPropertyRow {
            label: "width",
            value: note_tuning.width_delta.to_string(),
            detail: Some(String::from("callout width delta")),
        },
        InspectorPropertyRow {
            label: "hint",
            value: note_tuning.hint.label().to_owned(),
            detail: Some(String::from("route preference")),
        },
        InspectorPropertyRow {
            label: "step",
            value: playback_index
                .saturating_add(1)
                .min(playback_total.max(1))
                .to_string(),
            detail: Some(format!("[1..{}] staged replay step", playback_total.max(1))),
        },
    ];

    inspector::render_property_inspector(
        frame,
        area,
        InspectorHeader {
            id: crate::ui::input::ElementId::SECTION_DEMO,
            element: "Demo section",
            relation_label: None,
        },
        &properties,
        selected_property,
        &[
            option.label,
            option.body,
            "]/down next  [/up prev",
            "PgUp/PgDn move panel",
            "+/- adjust  r reset  esc close",
        ],
    );
}

pub fn render_cta_inspector(
    frame: &mut ratatui::Frame,
    area: Rect,
    selected_property: usize,
    state: &CtaState,
) {
    let properties = vec![
        InspectorPropertyRow {
            label: "layout",
            value: match cta_layout_variant(state) {
                1 => String::from("rail"),
                2 => String::from("launcher"),
                _ => String::from("menu"),
            },
            detail: Some(String::from("[0..2] menu / rail / launcher")),
        },
        InspectorPropertyRow {
            label: "copy",
            value: match state.copy_variant as usize % CTA_COPY_SETS.len() {
                1 => String::from("technical"),
                2 => String::from("business"),
                _ => String::from("direct"),
            },
            detail: Some(String::from("[0..2] route tone")),
        },
        InspectorPropertyRow {
            label: "footer",
            value: match state.footer_variant % 3 {
                1 => String::from("license"),
                2 => String::from("quiet"),
                _ => String::from("full"),
            },
            detail: Some(String::from("[0..2] supporting footer tone")),
        },
    ];

    inspector::render_property_inspector(
        frame,
        area,
        InspectorHeader {
            id: crate::ui::input::ElementId::SECTION_CTA,
            element: "CTA section",
            relation_label: Some(("goal", "choose the next path")),
        },
        &properties,
        selected_property,
        &[
            "]/down next  [/up prev",
            "PgUp/PgDn move panel",
            "+/- adjust  r reset  esc close",
        ],
    );
}

pub fn cta_property_count() -> usize {
    3
}

pub fn handle_cta_inspector_key(
    state: &mut CtaState,
    key: ratzilla::event::KeyCode,
    selected_property: usize,
) {
    match selected_property {
        0 => cycle_cta_field(&mut state.layout_variant, 3, 0, key),
        1 => cycle_cta_field(&mut state.copy_variant, CTA_COPY_SETS.len() as u16, 0, key),
        2 => cycle_cta_field(&mut state.footer_variant, 3, 0, key),
        _ => {}
    }
}

fn cycle_cta_field(field: &mut u16, len: u16, default: u16, key: ratzilla::event::KeyCode) {
    match key {
        ratzilla::event::KeyCode::Char('+')
        | ratzilla::event::KeyCode::Char('=')
        | ratzilla::event::KeyCode::Right => {
            *field = (*field + 1) % len.max(1);
        }
        ratzilla::event::KeyCode::Char('-') | ratzilla::event::KeyCode::Left => {
            *field = if *field == 0 {
                len.saturating_sub(1)
            } else {
                *field - 1
            };
        }
        ratzilla::event::KeyCode::Char('r') => {
            *field = default;
        }
        _ => {}
    }
}

pub fn section_index(id: &str) -> Option<usize> {
    HOME_SECTIONS.iter().position(|section| section.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_callout_text_rect_reserves_right_gutter() {
        let rect = demo_callout_text_rect(Rect::new(0, 0, 30, 8));
        assert_eq!(rect.x, 3);
        assert_eq!(rect.width, 26);
    }

    #[test]
    fn demo_callout_layouts_stay_within_notes_area() {
        let area = Rect::new(0, 0, 38, 28);
        let layouts =
            demo_callout_layouts(area, CALLOUTS_CONTRAST, &DEMO_NOTE_TUNINGS_DEFAULT, None);

        assert_eq!(layouts.len(), 3);
        assert!(layouts.iter().all(|layout| {
            layout.rect.x >= area.x
                && layout.rect.y >= area.y
                && layout.rect.x.saturating_add(layout.rect.width)
                    <= area.x.saturating_add(area.width)
                && layout.rect.y.saturating_add(layout.rect.height)
                    <= area.y.saturating_add(area.height)
        }));
    }

    #[test]
    fn demo_callout_layouts_collapse_bodies_when_height_is_tight() {
        let area = Rect::new(0, 0, 38, 22);
        let layouts = demo_callout_layouts(
            area,
            CALLOUTS_CONTRAST,
            &DEMO_NOTE_TUNINGS_DEFAULT,
            Some(DemoAnchor::Verify),
        );

        assert_eq!(layouts.len(), 3);
        assert_eq!(layouts.iter().filter(|layout| layout.show_body).count(), 1);
        assert!(demo_callout_layout_fits(area, &layouts));
    }
}
