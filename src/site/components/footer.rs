use ratatui::{
    layout::Alignment,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::ui::chrome::colors;

pub fn render_footer(frame: &mut Frame, area: ratatui::layout::Rect, scroll: u16, max_scroll: u16) {
    let progress = if max_scroll == 0 {
        "top".to_owned()
    } else {
        format!("{:>3}%", (scroll as u32 * 100 / max_scroll as u32).min(100))
    };

    let footer = Line::from(vec![
        Span::styled("Scroll ", Style::default().fg(colors::MUTED)),
        Span::styled(progress, Style::default().fg(colors::TEXT)),
        Span::styled(
            "  |  j/k, wheel, PgUp/PgDn  |  ",
            Style::default().fg(colors::MUTED),
        ),
        Span::styled(
            "GitHub",
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::UNDERLINED),
        ),
        Span::raw("  "),
        Span::styled(
            "Blog",
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::UNDERLINED),
        ),
        Span::raw("  "),
        Span::styled(
            "Contact",
            Style::default()
                .fg(colors::ACCENT)
                .add_modifier(Modifier::UNDERLINED),
        ),
        Span::styled(
            "  GPL-3.0 + Business License",
            Style::default().fg(colors::MUTED),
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
