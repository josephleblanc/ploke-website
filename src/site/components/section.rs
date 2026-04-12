use ratatui::{
    buffer::Buffer,
    layout::Alignment,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Paragraph, Widget, Wrap},
};

use crate::{site::components::eval_playback::EvalPlaybackRun, ui::chrome::colors};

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
}

pub const DEMO_COPY_OPTIONS: [DemoCopy; 4] = [
    DemoCopy {
        label: "contrast",
        body: "Same workflow, better substrate: structured code items and graph links replace grep-heavy guesswork.",
    },
    DemoCopy {
        label: "efficiency",
        body: "The agent is still reading, editing, and checking, but Ploke shortens the path by resolving code structure first.",
    },
    DemoCopy {
        label: "graph",
        body: "This run surfaces where graph context helps most: symbol resolution, neighbor expansion, and structure-aware edits.",
    },
    DemoCopy {
        label: "proof",
        body: "Watch the raw eval record, then compare which moments are generic agent behavior versus Ploke-specific graph assistance.",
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
    playback_index: usize,
    has_next: bool,
) {
    if area.width < 8 || area.height < 6 {
        return;
    }

    let content = Rect::new(
        area.x.saturating_add(4),
        area.y.saturating_add(2),
        area.width.saturating_sub(8),
        area.height.saturating_sub(5),
    );
    let header_height = 5;
    let header = Rect::new(
        content.x,
        content.y,
        content.width,
        content.height.min(header_height),
    );
    let playback_y = header.y.saturating_add(header.height).saturating_add(1);
    let playback_height = content
        .height
        .saturating_sub(header.height)
        .saturating_sub(1)
        .max(8);
    let playback_rect = Rect::new(content.x, playback_y, content.width, playback_height);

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
                format!("[{}] ", demo_copy(copy_index).label),
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                demo_copy(copy_index).body,
                Style::default().fg(colors::TEXT),
            ),
        ]),
    ]))
    .wrap(Wrap { trim: true })
    .render(header, buffer);

    playback.render_demo(buffer, playback_rect, playback_index);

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

pub fn render_demo_inspector(
    frame: &mut ratatui::Frame,
    area: Rect,
    selected_property: usize,
    copy_index: u16,
) {
    let selected = selected_property == 0;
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
            if selected {
                Span::styled(">", Style::default().fg(colors::ACCENT))
            } else {
                Span::styled(" ", Style::default().fg(colors::MUTED))
            },
            Span::styled(" copy ", Style::default().fg(colors::TEXT)),
            Span::styled(
                copy_index.to_string(),
                if selected {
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
        Line::raw(""),
        Line::from(Span::styled(
            option.label,
            Style::default().fg(colors::ACCENT),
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
