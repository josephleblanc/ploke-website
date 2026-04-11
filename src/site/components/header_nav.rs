use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use ratzilla::event::KeyCode;

use crate::{
    site::{
        graph::{
            self, Controls, HeaderButtonId, SectionId, UiNode, SECTION_CTA, SECTION_DEMO,
            SECTION_EVALS, SECTION_HERO,
        },
        inspector::{self, InspectorHeader},
        spacing::{InspectSpacing, Spacing, SpacingField, SpacingFieldSpec},
    },
    ui::{
        chrome::colors,
        input::{ElementId, InteractiveRegion},
    },
};

const DEFAULT_NAV_SPACING: Spacing = Spacing::nav_button();
const NAV_BUTTON_SPACING_FIELDS: &[SpacingFieldSpec] = &[
    SpacingFieldSpec::new(SpacingField::PaddingX, "padding_x", 0, 8),
    SpacingFieldSpec::new(SpacingField::PaddingLeft, "padding_left", 0, 8),
    SpacingFieldSpec::new(SpacingField::PaddingRight, "padding_right", 0, 8),
    SpacingFieldSpec::new(SpacingField::GapX, "gap_x", 0, 8),
];

pub struct HeaderNav {
    buttons: [HeaderButton; 6],
}

impl HeaderNav {
    pub fn new() -> Self {
        Self {
            buttons: [
                HeaderButton::new(
                    graph::NAV_PRODUCT,
                    "Product",
                    NavActivation::Product,
                    Some(Controls::new(graph::NAV_PRODUCT, SECTION_HERO)),
                ),
                HeaderButton::new(
                    graph::NAV_DEMO,
                    "Demo",
                    NavActivation::Section("demo"),
                    Some(Controls::new(graph::NAV_DEMO, SECTION_DEMO)),
                ),
                HeaderButton::new(
                    graph::NAV_EVALS,
                    "Evals",
                    NavActivation::Section("evals"),
                    Some(Controls::new(graph::NAV_EVALS, SECTION_EVALS)),
                ),
                HeaderButton::new(graph::NAV_GITHUB, "GitHub", NavActivation::Never, None),
                HeaderButton::new(
                    graph::NAV_LICENSE,
                    "License",
                    NavActivation::Section("cta"),
                    Some(Controls::new(graph::NAV_LICENSE, SECTION_CTA)),
                ),
                HeaderButton::new(
                    graph::NAV_CONTACT,
                    "Contact",
                    NavActivation::Section("cta"),
                    Some(Controls::new(graph::NAV_CONTACT, SECTION_CTA)),
                ),
            ],
        }
    }

    pub fn render(
        &self,
        frame: &mut Frame,
        area: Rect,
        active_section: &'static str,
        selected: Option<ElementId>,
    ) {
        let nav = Line::from(self.spans(active_section, selected));
        frame.render_widget(
            Paragraph::new(nav).block(
                Block::default()
                    .borders(Borders::BOTTOM)
                    .border_style(Style::default().fg(colors::BORDER)),
            ),
            area,
        );
    }

    pub fn collect_interactive_regions(&self, area: Rect, out: &mut Vec<InteractiveRegion>) {
        let mut x = area.x;
        for button in &self.buttons {
            let width = button.width();
            out.push(
                InteractiveRegion::new(button.inspect_id(), Rect::new(x, area.y, width, 1))
                    .focusable(),
            );
            x = x.saturating_add(width).saturating_add(button.gap_x());
        }
    }

    pub fn button(&self, id: ElementId) -> Option<&HeaderButton> {
        self.buttons.iter().find(|button| button.inspect_id() == id)
    }

    pub fn button_mut(&mut self, id: ElementId) -> Option<&mut HeaderButton> {
        self.buttons
            .iter_mut()
            .find(|button| button.inspect_id() == id)
    }

    fn spans(
        &self,
        active_section: &'static str,
        selected: Option<ElementId>,
    ) -> Vec<Span<'static>> {
        let mut spans = Vec::with_capacity(self.buttons.len().saturating_mul(2).saturating_sub(1));
        for (index, button) in self.buttons.iter().enumerate() {
            spans.push(button.span(
                button.is_active(active_section),
                selected == Some(button.inspect_id()),
            ));
            if index + 1 < self.buttons.len() {
                spans.push(Span::raw(" ".repeat(button.gap_x() as usize)));
            }
        }
        spans
    }
}

impl Default for HeaderNav {
    fn default() -> Self {
        Self::new()
    }
}

pub struct HeaderButton {
    id: HeaderButtonId,
    label: &'static str,
    activation: NavActivation,
    controls: Option<Controls<HeaderButtonId, SectionId>>,
    spacing: Spacing,
}

impl HeaderButton {
    fn new(
        id: HeaderButtonId,
        label: &'static str,
        activation: NavActivation,
        controls: Option<Controls<HeaderButtonId, SectionId>>,
    ) -> Self {
        Self {
            id,
            label,
            activation,
            controls,
            spacing: DEFAULT_NAV_SPACING,
        }
    }

    fn inspect_id(&self) -> ElementId {
        self.id.into()
    }

    pub fn width(&self) -> u16 {
        self.label
            .len()
            .saturating_add(self.padding_left() as usize)
            .saturating_add(self.padding_right() as usize)
            .min(u16::MAX as usize) as u16
    }

    fn is_active(&self, active_section: &str) -> bool {
        match self.activation {
            NavActivation::Product => active_section != "evals" && active_section != "cta",
            NavActivation::Section(section) => active_section == section,
            NavActivation::Never => false,
        }
    }

    fn span(&self, active: bool, selected: bool) -> Span<'static> {
        let style = if selected {
            Style::default()
                .fg(colors::BG)
                .bg(colors::TEXT)
                .add_modifier(Modifier::BOLD)
        } else if active {
            Style::default()
                .fg(colors::BG)
                .bg(colors::ACCENT)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(colors::MUTED).bg(colors::PANEL)
        };
        Span::styled(
            format!(
                "{}{}{}",
                " ".repeat(self.padding_left() as usize),
                self.label,
                " ".repeat(self.padding_right() as usize)
            ),
            style,
        )
    }

    pub fn render_inspector(&self, frame: &mut Frame, area: Rect, selected_property: usize) {
        inspector::render_spacing_inspector(
            frame,
            area,
            InspectorHeader {
                id: self.inspect_id(),
                element: self.label,
                relation_label: Some(("controls", self.controls_label())),
            },
            self,
            selected_property,
        );
    }

    pub fn handle_inspector_key(&mut self, key: KeyCode, selected_property: usize) {
        inspector::handle_spacing_key(self, key, selected_property);
    }

    pub fn property_count(&self) -> usize {
        inspector::spacing_property_count(self)
    }

    fn padding_left(&self) -> u16 {
        self.spacing.padding.left
    }

    fn padding_right(&self) -> u16 {
        self.spacing.padding.right
    }

    fn gap_x(&self) -> u16 {
        self.spacing.gap.x
    }

    fn controls_label(&self) -> &'static str {
        self.controls
            .map(|relation| relation.target.path())
            .unwrap_or("none")
    }
}

impl InspectSpacing for HeaderButton {
    fn spacing(&self) -> &Spacing {
        &self.spacing
    }

    fn spacing_mut(&mut self) -> &mut Spacing {
        &mut self.spacing
    }

    fn spacing_defaults(&self) -> Spacing {
        DEFAULT_NAV_SPACING
    }

    fn spacing_fields(&self) -> &'static [SpacingFieldSpec] {
        NAV_BUTTON_SPACING_FIELDS
    }
}

#[derive(Clone, Copy)]
enum NavActivation {
    Product,
    Section(&'static str),
    Never,
}
