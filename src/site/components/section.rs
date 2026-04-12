use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Paragraph, Widget, Wrap},
};

use crate::{site::components::eval_playback::EvalPlaybackRun, ui::chrome::colors};

#[derive(Clone, Copy)]
pub struct HomeSection {
    pub id: &'static str,
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub role: &'static str,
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
    elapsed: std::time::Duration,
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
    ]))
    .wrap(Wrap { trim: true })
    .render(header, buffer);

    playback.render_demo(buffer, playback_rect, elapsed);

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

pub fn section_index(id: &str) -> Option<usize> {
    HOME_SECTIONS.iter().position(|section| section.id == id)
}
