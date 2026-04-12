use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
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
    },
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
    DemoNoteTuning::new(0, 0, 0, RouteHint::HorizontalFirst),
    DemoNoteTuning::new(0, 0, 0, RouteHint::HorizontalFirst),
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
        body: "The run starts with a seeded prompt, not an empty context window. Hybrid dense + sparse retrieval gives the model a starting neighborhood before graph traversal begins.",
    },
    DemoCallout {
        anchor: DemoAnchor::Graph,
        title: "Expand through graph links",
        body: "Not flat nearest chunks. Pull related definitions and neighbors into view, then follow the structure the codebase already has.",
    },
    DemoCallout {
        anchor: DemoAnchor::Verify,
        title: "Verify with bounded checks",
        body: "Not open-ended shell drift. Run focused checks after the edit lands so the loop closes with legible verification.",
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

pub fn render_section(buffer: &mut Buffer, area: Rect, section: HomeSection, has_next: bool) {
    if area.width < 8 || area.height < 6 {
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
    let content = Rect::new(
        area.x.saturating_add(4),
        area.y.saturating_add(2),
        area.width.saturating_sub(8),
        area.height.saturating_sub(5),
    );
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(7), Constraint::Min(12)])
        .split(content);
    let lower = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(54),
            Constraint::Length(7),
            Constraint::Percentage(39),
        ])
        .split(layout[1]);
    let playback_rect = lower[0];
    let connector_rect = lower[1];
    let notes_rect = lower[2];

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

    let layouts = demo_callout_layouts(area, callouts.len(), note_tunings);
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
        let mut lines = vec![
            Line::from(Span::styled(callout.title, title_style)),
            Line::raw(""),
        ];
        lines.extend(
            callout
                .body
                .split('\n')
                .map(|line| Line::from(Span::styled(line, body_style))),
        );
        Paragraph::new(Text::from(lines))
            .block(
                Block::bordered()
                    .border_style(Style::default().fg(if active {
                        colors::ACCENT
                    } else {
                        colors::BORDER
                    }))
                    .style(Style::default().bg(colors::PANEL)),
            )
            .wrap(Wrap { trim: true })
            .render(rect, buffer);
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

    let layouts = demo_callout_layouts(notes_rect, callouts.len(), note_tunings);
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
    let bound = bind_graph(&graph, |target, items| match *target {
        DemoTarget::Playback(anchor) => demo_info.anchor_point(anchor).map(|(x, y)| Anchor {
            x,
            y,
            side: AnchorSide::Right,
        }),
        DemoTarget::Note(index) => items.get(index).map(|item| Anchor {
            x: item.rect.x.saturating_sub(1),
            y: item.rect.y.saturating_add(item.rect.height / 2),
            side: AnchorSide::Left,
        }),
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
    count: usize,
    note_tunings: &[DemoNoteTuning],
) -> Vec<DemoCalloutLayout> {
    if count == 0 || area.width < 20 || area.height < 8 {
        return Vec::new();
    }

    let box_height = 7;
    let gap = 2;
    let total_height = count as u16 * box_height + count.saturating_sub(1) as u16 * gap;
    let top_inset = area.height.saturating_sub(total_height) / 2;
    let max_inset = area.width.saturating_sub(24);
    let inset_pattern = [4_u16, 0_u16, 6_u16];
    let width_pattern = [34_u16, 39_u16, 33_u16];

    let mut layouts = Vec::with_capacity(count);
    let mut cursor_y = area.y.saturating_add(top_inset);
    for index in 0..count {
        let tuning = note_tunings
            .get(index)
            .copied()
            .unwrap_or(DEMO_NOTE_TUNINGS_DEFAULT[index % DEMO_NOTE_TUNINGS_DEFAULT.len()]);
        let width = (width_pattern[index % width_pattern.len()] as i16 + tuning.width_delta)
            .clamp(24, area.width as i16) as u16;
        let inset = (inset_pattern[index % inset_pattern.len()] as i16 + tuning.inset_dx)
            .clamp(0, max_inset as i16) as u16;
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
        layouts.push(DemoCalloutLayout { rect });
        cursor_y = cursor_y.saturating_add(box_height).saturating_add(gap);
    }
    layouts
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
    let copy_selected = selected_property == 0;
    let connector_selected = selected_property == 1;
    let note_selected = selected_property == 2;
    let note_x_selected = selected_property == 3;
    let note_y_selected = selected_property == 4;
    let note_w_selected = selected_property == 5;
    let note_hint_selected = selected_property == 6;
    let playback_selected = selected_property == 7;
    let option = demo_copy(copy_index);
    let lines = vec![
        Line::from(vec![
            Span::styled("id       ", Style::default().fg(colors::MUTED)),
            Span::styled(
                "site::page::home::section::demo",
                Style::default().fg(colors::TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("element  ", Style::default().fg(colors::MUTED)),
            Span::styled("Demo section", Style::default().fg(colors::TEXT)),
        ]),
        Line::raw(""),
        Line::from(vec![
            if copy_selected {
                Span::styled(">", Style::default().fg(colors::ACCENT))
            } else {
                Span::styled(" ", Style::default().fg(colors::MUTED))
            },
            Span::styled(" copy ", Style::default().fg(colors::TEXT)),
            Span::styled(
                copy_index.to_string(),
                if copy_selected {
                    Style::default()
                        .fg(colors::BG)
                        .bg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(colors::ACCENT)
                },
            ),
            Span::styled(
                format!("  [0..{}]", DEMO_COPY_OPTIONS.len() - 1),
                Style::default().fg(colors::MUTED),
            ),
        ]),
        Line::from(vec![
            if connector_selected {
                Span::styled(">", Style::default().fg(colors::ACCENT))
            } else {
                Span::styled(" ", Style::default().fg(colors::MUTED))
            },
            Span::styled(" line ", Style::default().fg(colors::TEXT)),
            Span::styled(
                connector_style_index.to_string(),
                if connector_selected {
                    Style::default()
                        .fg(colors::BG)
                        .bg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(colors::ACCENT)
                },
            ),
            Span::styled(
                format!(
                    "  [0..{}] {}",
                    DEMO_CONNECTOR_STYLES.len() - 1,
                    DEMO_CONNECTOR_STYLES
                        [connector_style_index as usize % DEMO_CONNECTOR_STYLES.len()]
                    .label()
                ),
                Style::default().fg(colors::MUTED),
            ),
        ]),
        Line::from(vec![
            if note_selected {
                Span::styled(">", Style::default().fg(colors::ACCENT))
            } else {
                Span::styled(" ", Style::default().fg(colors::MUTED))
            },
            Span::styled(" note ", Style::default().fg(colors::TEXT)),
            Span::styled(
                note_index.to_string(),
                if note_selected {
                    Style::default()
                        .fg(colors::BG)
                        .bg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(colors::ACCENT)
                },
            ),
            Span::styled("  [0..2]", Style::default().fg(colors::MUTED)),
        ]),
        Line::from(vec![
            if note_x_selected {
                Span::styled(">", Style::default().fg(colors::ACCENT))
            } else {
                Span::styled(" ", Style::default().fg(colors::MUTED))
            },
            Span::styled(" x    ", Style::default().fg(colors::TEXT)),
            Span::styled(
                note_tuning.inset_dx.to_string(),
                if note_x_selected {
                    Style::default()
                        .fg(colors::BG)
                        .bg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(colors::ACCENT)
                },
            ),
        ]),
        Line::from(vec![
            if note_y_selected {
                Span::styled(">", Style::default().fg(colors::ACCENT))
            } else {
                Span::styled(" ", Style::default().fg(colors::MUTED))
            },
            Span::styled(" y    ", Style::default().fg(colors::TEXT)),
            Span::styled(
                note_tuning.y_offset.to_string(),
                if note_y_selected {
                    Style::default()
                        .fg(colors::BG)
                        .bg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(colors::ACCENT)
                },
            ),
        ]),
        Line::from(vec![
            if note_w_selected {
                Span::styled(">", Style::default().fg(colors::ACCENT))
            } else {
                Span::styled(" ", Style::default().fg(colors::MUTED))
            },
            Span::styled(" width ", Style::default().fg(colors::TEXT)),
            Span::styled(
                note_tuning.width_delta.to_string(),
                if note_w_selected {
                    Style::default()
                        .fg(colors::BG)
                        .bg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(colors::ACCENT)
                },
            ),
        ]),
        Line::from(vec![
            if note_hint_selected {
                Span::styled(">", Style::default().fg(colors::ACCENT))
            } else {
                Span::styled(" ", Style::default().fg(colors::MUTED))
            },
            Span::styled(" hint ", Style::default().fg(colors::TEXT)),
            Span::styled(
                note_tuning.hint.label(),
                if note_hint_selected {
                    Style::default()
                        .fg(colors::BG)
                        .bg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(colors::ACCENT)
                },
            ),
        ]),
        Line::from(vec![
            if playback_selected {
                Span::styled(">", Style::default().fg(colors::ACCENT))
            } else {
                Span::styled(" ", Style::default().fg(colors::MUTED))
            },
            Span::styled(" step ", Style::default().fg(colors::TEXT)),
            Span::styled(
                playback_index
                    .saturating_add(1)
                    .min(playback_total)
                    .to_string(),
                if playback_selected {
                    Style::default()
                        .fg(colors::BG)
                        .bg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(colors::ACCENT)
                },
            ),
            Span::styled(
                format!("  [1..{}]", playback_total.max(1)),
                Style::default().fg(colors::MUTED),
            ),
        ]),
        Line::raw(""),
        Line::from(Span::styled(
            option.label,
            Style::default().fg(colors::ACCENT),
        )),
        Line::from(Span::styled(
            format!(
                "connector {}",
                DEMO_CONNECTOR_STYLES[connector_style_index as usize % DEMO_CONNECTOR_STYLES.len()]
                    .label()
            ),
            Style::default().fg(colors::TEXT),
        )),
        Line::from(Span::styled(option.body, Style::default().fg(colors::TEXT))),
        Line::raw(""),
        Line::from(Span::styled(
            "]/down next  [/up prev",
            Style::default().fg(colors::MUTED),
        )),
        Line::from(Span::styled(
            "+/- adjust  r reset  esc close",
            Style::default().fg(colors::MUTED),
        )),
    ];

    frame.render_widget(
        Paragraph::new(Text::from(lines))
            .block(
                Block::bordered()
                    .title(" Inspector ")
                    .border_style(Style::default().fg(colors::ACCENT))
                    .style(Style::default().bg(colors::PANEL)),
            )
            .wrap(Wrap { trim: true })
            .alignment(Alignment::Left),
        area,
    );
}

pub fn section_index(id: &str) -> Option<usize> {
    HOME_SECTIONS.iter().position(|section| section.id == id)
}
