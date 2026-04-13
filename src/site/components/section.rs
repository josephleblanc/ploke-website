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

pub const HOME_SECTIONS: [HomeSection; 6] = [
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
        title: "Make the code graph idea concrete.",
        role: "Explain native Rust parsing, structural context, and why raw file stuffing is weaker.",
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
        title: "Route the reader without interrupting the story.",
        role: "GitHub for open source users, Blog for technical depth, Contact for commercial license.",
    },
    HomeSection {
        id: "more-info",
        eyebrow: "06 / more info",
        title: "Leave room for supporting material.",
        role: "Licensing, architecture notes, benchmarks, FAQ, or investor-facing context.",
    },
];

pub fn render_section(
    buffer: &mut Buffer,
    area: Rect,
    section: HomeSection,
    has_next: bool,
    explanation_state: &ExplanationGraphState,
) {
    if area.width < 8 || area.height < 6 {
        return;
    }

    if section.id == "explanation" {
        render_explanation_section(buffer, area, section, has_next, explanation_state);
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

fn render_explanation_section(
    buffer: &mut Buffer,
    area: Rect,
    section: HomeSection,
    has_next: bool,
    explanation_state: &ExplanationGraphState,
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

    let stacked = content.width < 110;
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(if stacked { 9 } else { 7 }),
            Constraint::Min(14),
        ])
        .split(content);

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
            Span::styled("goal ", Style::default().fg(colors::ACCENT)),
            Span::styled(
                "Take one frozen extractor artifact, fit it into a declared frame, and make the resulting footprint measurable enough for website composition.",
                Style::default().fg(colors::TEXT),
            ),
        ]),
    ]))
    .wrap(Wrap { trim: true })
    .render(vertical[0], buffer);

    let lower = explanation_lower_layout(vertical[1], stacked);
    render_explanation_summary(buffer, lower[0], explanation_state);
    render_explanation_graph_section(buffer, lower[1], explanation_state);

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
    if area.width < 8 || area.height < 6 {
        return None;
    }
    let content_inset_x = if area.width < 96 { 2 } else { 4 };
    let content_inset_y = 2;
    let content = Rect::new(
        area.x.saturating_add(content_inset_x),
        area.y.saturating_add(content_inset_y),
        area.width.saturating_sub(content_inset_x.saturating_mul(2)),
        area.height
            .saturating_sub(content_inset_y.saturating_add(3)),
    );
    let stacked = content.width < 110;
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(if stacked { 9 } else { 7 }),
            Constraint::Min(14),
        ])
        .split(content);
    Some(explanation_lower_layout(vertical[1], stacked)[1])
}

fn explanation_lower_layout(area: Rect, stacked: bool) -> Vec<Rect> {
    if stacked {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(8), Constraint::Min(10)])
            .split(area)
            .to_vec()
    } else {
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
            .split(area)
            .to_vec()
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

    let layouts = demo_callout_layouts(area, callouts, note_tunings);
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
        lines.extend(
            callout
                .body
                .split('\n')
                .map(|line| Line::from(Span::styled(line, body_style))),
        );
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

    let layouts = demo_callout_layouts(notes_rect, callouts, note_tunings);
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
    surface.x = playback_rect.x.saturating_add(2);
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
) -> Vec<DemoCalloutLayout> {
    let count = callouts.len();
    if count == 0 || area.width < 20 || area.height < 8 {
        return Vec::new();
    }

    let single_column = area.width < 42;
    let gap = if single_column { 0 } else { 2 };
    let max_inset = if single_column {
        0
    } else {
        area.width.saturating_sub(24)
    };
    let inset_pattern = [4_u16, 0_u16, 6_u16];
    let width_pattern = [31_u16, 35_u16, 30_u16];
    let mut box_heights = Vec::with_capacity(count);
    let mut total_height = 0u16;
    for (index, callout) in callouts.iter().enumerate() {
        let tuning = note_tunings
            .get(index)
            .copied()
            .unwrap_or(DEMO_NOTE_TUNINGS_DEFAULT[index % DEMO_NOTE_TUNINGS_DEFAULT.len()]);
        let width = if single_column {
            area.width
        } else {
            (width_pattern[index % width_pattern.len()] as i16 + tuning.width_delta)
                .clamp(24, area.width as i16) as u16
        };
        let height = demo_callout_height(*callout, width);
        box_heights.push(height);
        total_height = total_height.saturating_add(height);
    }
    total_height = total_height.saturating_add(count.saturating_sub(1) as u16 * gap);
    let top_inset = area.height.saturating_sub(total_height) / 2;

    let mut layouts = Vec::with_capacity(count);
    let mut cursor_y = area.y.saturating_add(top_inset);
    for index in 0..count {
        let tuning = note_tunings
            .get(index)
            .copied()
            .unwrap_or(DEMO_NOTE_TUNINGS_DEFAULT[index % DEMO_NOTE_TUNINGS_DEFAULT.len()]);
        let box_height = box_heights[index];
        let width = if single_column {
            area.width
        } else {
            (width_pattern[index % width_pattern.len()] as i16 + tuning.width_delta)
                .clamp(24, area.width as i16) as u16
        };
        let inset = if single_column {
            0
        } else {
            (inset_pattern[index % inset_pattern.len()] as i16 + tuning.inset_dx)
                .clamp(0, max_inset as i16) as u16
        };
        let y = (cursor_y as i16 + tuning.y_offset).clamp(
            area.y as i16,
            area.y
                .saturating_add(area.height.saturating_sub(box_height)) as i16,
        ) as u16;
        let rect = Rect::new(
            area.x.saturating_add(inset),
            y,
            width,
            box_height.min(area.y.saturating_add(area.height).saturating_sub(y)),
        );
        layouts.push(DemoCalloutLayout {
            rect,
            anchor: Anchor::rect_edge(rect, AnchorSide::Left).offset(1, 0),
        });
        cursor_y = cursor_y.saturating_add(box_height).saturating_add(gap);
    }
    layouts
}

fn demo_callout_height(callout: DemoCallout, width: u16) -> u16 {
    let inner = Block::bordered().inner(Rect::new(0, 0, width, u16::MAX));
    let text_rect = demo_callout_text_rect(inner);
    let text_width = text_rect.width.max(1) as usize;
    let title_lines = wrapped_text_lines(callout.title, text_width);
    let body_lines = callout
        .body
        .split('\n')
        .map(|line| wrapped_text_lines(line, text_width))
        .sum::<u16>();
    let text_height = title_lines.saturating_add(body_lines.max(1));
    text_height.saturating_add(2).max(7)
}

fn demo_callout_text_rect(inner: Rect) -> Rect {
    let left_lane = inner.width.min(3);
    Rect::new(
        inner.x.saturating_add(left_lane),
        inner.y,
        inner.width.saturating_sub(left_lane),
        inner.height,
    )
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

pub fn section_index(id: &str) -> Option<usize> {
    HOME_SECTIONS.iter().position(|section| section.id == id)
}
