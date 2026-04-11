use ratatui::{
    layout::Alignment,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Padding},
};

pub fn outer_shell_block() -> Block<'static> {
    Block::bordered()
        .title_top(Line::from(vec![
            Span::styled(
                " PLOKE ",
                Style::default().fg(colors::ACCENT).bg(colors::PANEL),
            ),
            Span::raw("  "),
            Span::styled(
                "code graph context for terminal-native LLM collaboration",
                Style::default().fg(colors::MUTED),
            ),
        ]))
        .title_alignment(Alignment::Left)
        .border_type(BorderType::Rounded)
        .style(Style::default().fg(colors::BORDER).bg(colors::BG))
}

pub fn panel_block(title: &'static str) -> Block<'static> {
    Block::default()
        .title(format!(" {title} "))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(colors::BORDER))
        .style(Style::default().bg(colors::PANEL))
        .padding(Padding::new(1, 1, 0, 0))
}

pub fn nav_chip(label: &'static str, active: bool) -> Span<'static> {
    let style = if active {
        Style::default()
            .fg(colors::BG)
            .bg(colors::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(colors::MUTED).bg(colors::PANEL)
    };
    Span::styled(format!(" {label} "), style)
}

pub mod colors {
    use ratatui::style::Color;

    pub const BG: Color = Color::Rgb(7, 10, 14);
    pub const PANEL: Color = Color::Rgb(13, 18, 24);
    pub const BORDER: Color = Color::Rgb(56, 71, 82);
    pub const TEXT: Color = Color::Rgb(224, 232, 238);
    pub const MUTED: Color = Color::Rgb(132, 150, 163);
    pub const ACCENT: Color = Color::Rgb(106, 227, 153);
    pub const SUCCESS: Color = Color::Rgb(91, 214, 129);
    pub const DANGER: Color = Color::Rgb(255, 111, 97);
}
