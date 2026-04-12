use ratatui::{
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Paragraph},
    Frame,
};
use ratzilla::event::KeyCode;

use crate::{
    site::spacing::InspectSpacing,
    ui::{chrome::colors, input::ElementId},
};

pub struct InspectorHeader<'a> {
    pub id: ElementId,
    pub element: &'a str,
    pub relation_label: Option<(&'static str, &'a str)>,
}

pub fn spacing_property_count(target: &impl InspectSpacing) -> usize {
    target.spacing_property_count()
}

pub fn handle_spacing_key(
    target: &mut impl InspectSpacing,
    key: KeyCode,
    selected_property: usize,
) {
    match key {
        KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Right => {
            target.adjust_spacing_property(selected_property, 1)
        }
        KeyCode::Char('-') | KeyCode::Left => target.adjust_spacing_property(selected_property, -1),
        KeyCode::Char('r') => target.reset_spacing_property(selected_property),
        _ => {}
    }
}

pub fn render_spacing_inspector(
    frame: &mut Frame,
    area: ratatui::layout::Rect,
    header: InspectorHeader<'_>,
    target: &impl InspectSpacing,
    selected_property: usize,
) {
    let count = target.spacing_property_count();
    let selected_property = if count == 0 {
        0
    } else {
        selected_property % count
    };
    let mut lines = Vec::with_capacity(count.saturating_add(7));
    lines.push(Line::from(vec![
        Span::styled("id       ", Style::default().fg(colors::MUTED)),
        Span::styled(header.id.path(), Style::default().fg(colors::TEXT)),
    ]));
    lines.push(Line::from(vec![
        Span::styled("element  ", Style::default().fg(colors::MUTED)),
        Span::styled(header.element.to_owned(), Style::default().fg(colors::TEXT)),
    ]));

    if let Some((label, value)) = header.relation_label {
        lines.push(Line::from(vec![
            Span::styled(format!("{label:<9}"), Style::default().fg(colors::MUTED)),
            Span::styled(value.to_owned(), Style::default().fg(colors::TEXT)),
        ]));
    }

    lines.push(Line::raw(""));

    for index in 0..count {
        if let Some(property) = target.spacing_property(index) {
            let selected = selected_property == index;
            lines.push(Line::from(vec![
                property_marker(selected),
                Span::styled(
                    format!(" {} ", property.spec.label),
                    Style::default().fg(colors::TEXT),
                ),
                Span::styled(property.value.to_string(), property_value_style(selected)),
                Span::styled(
                    format!("  [{}..{}]", property.spec.min, property.spec.max),
                    Style::default().fg(colors::MUTED),
                ),
            ]));
        }
    }

    lines.push(Line::raw(""));
    lines.push(Line::from(Span::styled(
        "]/down next  [/up prev",
        Style::default().fg(colors::MUTED),
    )));
    lines.push(Line::from(Span::styled(
        "PgUp/PgDn move panel",
        Style::default().fg(colors::MUTED),
    )));
    lines.push(Line::from(Span::styled(
        "+/- adjust  r reset  esc close",
        Style::default().fg(colors::MUTED),
    )));

    frame.render_widget(
        Paragraph::new(Text::from(lines)).block(
            Block::bordered()
                .title(" Inspector ")
                .border_style(Style::default().fg(colors::ACCENT))
                .style(Style::default().bg(colors::PANEL)),
        ),
        area,
    );
}

fn property_marker(selected: bool) -> Span<'static> {
    if selected {
        Span::styled(">", Style::default().fg(colors::ACCENT))
    } else {
        Span::styled(" ", Style::default().fg(colors::MUTED))
    }
}

fn property_value_style(selected: bool) -> Style {
    if selected {
        Style::default()
            .fg(colors::BG)
            .bg(colors::ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(colors::ACCENT)
    }
}
