use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Paragraph, Wrap},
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

pub struct InspectorPropertyRow<'a> {
    pub label: &'a str,
    pub value: String,
    pub detail: Option<String>,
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
    area: Rect,
    header: InspectorHeader<'_>,
    target: &impl InspectSpacing,
    selected_property: usize,
) {
    let count = target.spacing_property_count();
    let mut properties = Vec::with_capacity(count);
    for index in 0..count {
        if let Some(property) = target.spacing_property(index) {
            properties.push(InspectorPropertyRow {
                label: property.spec.label,
                value: property.value.to_string(),
                detail: Some(format!(
                    "[{}..{}] default {}",
                    property.spec.min, property.spec.max, property.default
                )),
            });
        }
    }

    render_property_inspector(
        frame,
        area,
        header,
        &properties,
        selected_property,
        &[
            "]/down next  [/up prev",
            "PgUp/PgDn move panel",
            "+/- adjust  r reset  esc close",
        ],
    );
}

pub fn render_property_inspector(
    frame: &mut Frame,
    area: Rect,
    header: InspectorHeader<'_>,
    properties: &[InspectorPropertyRow<'_>],
    selected_property: usize,
    footer_lines: &[&str],
) {
    let count = properties.len();
    let selected_property = if count == 0 {
        0
    } else {
        selected_property % count
    };
    let mut lines = Vec::with_capacity(
        count
            .saturating_mul(2)
            .saturating_add(footer_lines.len())
            .saturating_add(5),
    );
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

    for (index, property) in properties.iter().enumerate() {
        let selected = selected_property == index;
        lines.push(Line::from(vec![
            property_marker(selected),
            Span::styled(
                format!(" {:<6}", property.label),
                Style::default().fg(colors::TEXT),
            ),
            Span::styled(property.value.as_str(), property_value_style(selected)),
        ]));
        if let Some(detail) = property.detail.as_deref() {
            lines.push(Line::from(vec![
                Span::styled("  ", Style::default().fg(colors::MUTED)),
                Span::styled(detail, Style::default().fg(colors::MUTED)),
            ]));
        }
    }

    lines.push(Line::raw(""));
    lines.extend(
        footer_lines
            .iter()
            .map(|line| Line::from(Span::styled(*line, Style::default().fg(colors::MUTED)))),
    );

    frame.render_widget(
        Paragraph::new(Text::from(lines))
            .block(
                Block::bordered()
                    .title(" Inspector ")
                    .border_style(Style::default().fg(colors::ACCENT))
                    .style(Style::default().bg(colors::PANEL)),
            )
            .wrap(Wrap { trim: true }),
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
