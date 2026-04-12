use std::marker::PhantomData;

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
            self, Contains, Controls, HeaderButtonId, HeaderNavId, SectionId, UiNode, SECTION_CTA,
            SECTION_DEMO, SECTION_EVALS, SECTION_HERO,
        },
        inspector::{self, InspectorHeader},
        spacing::{InspectSpacing, Spacing, SpacingField, SpacingFieldSpec},
    },
    ui::{
        chrome::colors,
        input::{ElementId, InteractiveRegion},
    },
};

pub type SiteHeaderNav = HeaderNav<PlokeHeaderNavScope>;

const HEADER_NAV_FIELDS: &[SpacingFieldSpec] = &[
    SpacingFieldSpec::new(SpacingField::Width, "align_x", 0, 2),
    SpacingFieldSpec::new(SpacingField::MinHeight, "align_y", 0, 2),
    SpacingFieldSpec::new(SpacingField::MarginTop, "offset_y", 0, 8),
    SpacingFieldSpec::new(SpacingField::Height, "row_height", 1, 8),
    SpacingFieldSpec::new(SpacingField::PaddingX, "button_padding_x", 0, 8),
    SpacingFieldSpec::new(SpacingField::PaddingY, "button_padding_y", 0, 4),
    SpacingFieldSpec::new(SpacingField::GapX, "gap_x", 0, 8),
];

pub trait HeaderNavScope {
    const ALIGN_X: AlignX;
    const ALIGN_Y: AlignY;
    const OFFSET_Y: u16;
    const ROW_HEIGHT: u16;
    const BUTTON_PADDING_X: u16;
    const BUTTON_PADDING_Y: u16;
    const GAP_X: u16;

    type ButtonVisuals: HeaderButtonVisuals;
}

pub trait HeaderButtonVisuals {
    fn style_for(state: HeaderButtonState) -> Style;
}

pub struct PlokeHeaderNavScope;

impl HeaderNavScope for PlokeHeaderNavScope {
    const ALIGN_X: AlignX = AlignX::Right;
    const ALIGN_Y: AlignY = AlignY::Bottom;
    const OFFSET_Y: u16 = 0;
    const ROW_HEIGHT: u16 = 1;
    const BUTTON_PADDING_X: u16 = 1;
    const BUTTON_PADDING_Y: u16 = 0;
    const GAP_X: u16 = 1;

    type ButtonVisuals = PlokeHeaderButtonVisuals;
}

pub struct PlokeHeaderButtonVisuals;

impl HeaderButtonVisuals for PlokeHeaderButtonVisuals {
    fn style_for(state: HeaderButtonState) -> Style {
        match state {
            HeaderButtonState::Selected => Style::default()
                .fg(colors::BG)
                .bg(colors::TEXT)
                .add_modifier(Modifier::BOLD),
            HeaderButtonState::Active => Style::default()
                .fg(colors::BG)
                .bg(colors::ACCENT)
                .add_modifier(Modifier::BOLD),
            HeaderButtonState::Idle => Style::default().fg(colors::MUTED).bg(colors::PANEL),
        }
    }
}

pub struct HeaderNav<S: HeaderNavScope> {
    buttons: [HeaderButton<S>; 6],
    contains: [Contains<HeaderNavId, HeaderButtonId>; 6],
    spacing: Spacing,
    defaults: Spacing,
}

impl HeaderNav<PlokeHeaderNavScope> {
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
            contains: [
                Contains::new(graph::HEADER_NAV, graph::NAV_PRODUCT),
                Contains::new(graph::HEADER_NAV, graph::NAV_DEMO),
                Contains::new(graph::HEADER_NAV, graph::NAV_EVALS),
                Contains::new(graph::HEADER_NAV, graph::NAV_GITHUB),
                Contains::new(graph::HEADER_NAV, graph::NAV_LICENSE),
                Contains::new(graph::HEADER_NAV, graph::NAV_CONTACT),
            ],
            spacing: default_spacing::<PlokeHeaderNavScope>(),
            defaults: default_spacing::<PlokeHeaderNavScope>(),
        }
    }
}

impl Default for HeaderNav<PlokeHeaderNavScope> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S: HeaderNavScope> HeaderNav<S> {
    pub fn render(
        &self,
        frame: &mut Frame,
        area: Rect,
        active_section: &'static str,
        selected: Option<ElementId>,
    ) {
        let chrome = Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::default().fg(colors::BORDER));
        let inner = chrome.inner(area);
        frame.render_widget(chrome, area);

        self.render_brand_rail(frame, inner);
        let layout = self.layout(inner);
        for (button, rect) in self.buttons.iter().zip(layout.button_rects) {
            if rect.width == 0 || rect.height == 0 {
                continue;
            }
            button.render(
                frame,
                rect,
                self.button_label_rect(rect),
                button.state(active_section, selected),
            );
        }
    }

    fn render_brand_rail(&self, frame: &mut Frame, area: Rect) {
        if area.width < 24 || area.height < 2 {
            return;
        }

        let right_label = "dev build";
        let right_width = right_label.len().min(u16::MAX as usize) as u16;
        let right_area = Rect::new(
            area.x + area.width.saturating_sub(right_width),
            area.y,
            right_width,
            1,
        );
        let left_width = right_area.x.saturating_sub(area.x).saturating_sub(2);
        let left_area = Rect::new(area.x, area.y, left_width, 1);

        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(
                    " PLOKE ",
                    Style::default()
                        .fg(colors::BG)
                        .bg(colors::ACCENT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(" "),
                Span::styled("code graph context", Style::default().fg(colors::TEXT)),
                Span::styled(" / terminal-native", Style::default().fg(colors::MUTED)),
            ])),
            left_area,
        );
        frame.render_widget(
            Paragraph::new(right_label).style(Style::default().fg(colors::MUTED)),
            right_area,
        );
    }

    pub fn collect_interactive_regions(&self, area: Rect, out: &mut Vec<InteractiveRegion>) {
        let inner = Block::default().borders(Borders::BOTTOM).inner(area);
        let layout = self.layout(inner);
        for (button, rect) in self.buttons.iter().zip(layout.button_rects) {
            if rect.width == 0 || rect.height == 0 {
                continue;
            }
            out.push(InteractiveRegion::new(button.inspect_id(), rect).focusable());
        }
        if layout.row.width > 0 && layout.row.height > 0 {
            out.push(InteractiveRegion::new(self.inspect_id(), layout.row).focusable());
        }
    }

    pub fn button(&self, id: ElementId) -> Option<&HeaderButton<S>> {
        self.buttons.iter().find(|button| button.inspect_id() == id)
    }

    pub fn button_mut(&mut self, id: ElementId) -> Option<&mut HeaderButton<S>> {
        self.buttons
            .iter_mut()
            .find(|button| button.inspect_id() == id)
    }

    pub fn render_inspector(&self, frame: &mut Frame, area: Rect, selected_property: usize) {
        inspector::render_spacing_inspector(
            frame,
            area,
            InspectorHeader {
                id: self.inspect_id(),
                element: "Header nav",
                relation_label: Some(("contains", self.contains_label())),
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

    pub fn inspect_id(&self) -> ElementId {
        ElementId::HEADER_NAV
    }

    fn layout(&self, area: Rect) -> HeaderNavLayout {
        let style = self.resolved_style();
        let row_height = style.row_height.max(style.button_height()).min(area.height);
        let total_width = self.total_width(style).min(area.width);
        let row_x = match style.align_x {
            AlignX::Left => area.x,
            AlignX::Center => area.x + area.width.saturating_sub(total_width) / 2,
            AlignX::Right => area.x + area.width.saturating_sub(total_width),
        };
        let base_y = match style.align_y {
            AlignY::Top => area.y,
            AlignY::Middle => area.y + area.height.saturating_sub(row_height) / 2,
            AlignY::Bottom => area.y + area.height.saturating_sub(row_height),
        };
        let max_y = area.y + area.height.saturating_sub(row_height);
        let row_y = base_y.saturating_add(style.offset_y).min(max_y);
        let row = Rect::new(row_x, row_y, total_width, row_height);

        let mut x = row.x;
        let mut button_rects = [Rect::default(); 6];
        for (rect, button) in button_rects.iter_mut().zip(&self.buttons) {
            let remaining = row.x.saturating_add(row.width).saturating_sub(x);
            let width = button.width(style).min(remaining);
            *rect = Rect::new(x, row.y, width, row.height);
            x = x.saturating_add(width).saturating_add(style.gap_x);
        }

        HeaderNavLayout { row, button_rects }
    }

    fn button_label_rect(&self, rect: Rect) -> Rect {
        let style = self.resolved_style();
        let label_x = rect.x.saturating_add(style.button_padding_x);
        let label_y = rect
            .y
            .saturating_add(style.button_padding_y)
            .min(rect.y + rect.height.saturating_sub(1));
        Rect::new(
            label_x,
            label_y,
            rect.width
                .saturating_sub(style.button_padding_x.saturating_mul(2)),
            1,
        )
    }

    fn total_width(&self, style: HeaderNavResolvedStyle) -> u16 {
        let button_widths = self.buttons.iter().fold(0_u16, |width, button| {
            width.saturating_add(button.width(style))
        });
        let gaps = style
            .gap_x
            .saturating_mul(self.buttons.len().saturating_sub(1) as u16);
        button_widths.saturating_add(gaps)
    }

    fn resolved_style(&self) -> HeaderNavResolvedStyle {
        HeaderNavResolvedStyle {
            align_x: AlignX::from_u16(self.spacing.size.width),
            align_y: AlignY::from_u16(self.spacing.size.min_height),
            offset_y: self.spacing.margin.top,
            row_height: self.spacing.size.height,
            button_padding_x: self.spacing.padding.left,
            button_padding_y: self.spacing.padding.top,
            gap_x: self.spacing.gap.x,
        }
    }

    fn contains_label(&self) -> &'static str {
        match self.contains.len() {
            6 => "6 header buttons",
            _ => "header buttons",
        }
    }
}

impl<S: HeaderNavScope> InspectSpacing for HeaderNav<S> {
    fn spacing(&self) -> &Spacing {
        &self.spacing
    }

    fn spacing_mut(&mut self) -> &mut Spacing {
        &mut self.spacing
    }

    fn spacing_defaults(&self) -> Spacing {
        self.defaults
    }

    fn spacing_fields(&self) -> &'static [SpacingFieldSpec] {
        HEADER_NAV_FIELDS
    }
}

pub struct HeaderButton<S: HeaderNavScope> {
    id: HeaderButtonId,
    label: &'static str,
    activation: NavActivation,
    controls: Option<Controls<HeaderButtonId, SectionId>>,
    _scope: PhantomData<S>,
}

impl<S: HeaderNavScope> HeaderButton<S> {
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
            _scope: PhantomData,
        }
    }

    fn inspect_id(&self) -> ElementId {
        self.id.into()
    }

    fn width(&self, style: HeaderNavResolvedStyle) -> u16 {
        self.label
            .len()
            .saturating_add(style.button_padding_x.saturating_mul(2) as usize)
            .min(u16::MAX as usize) as u16
    }

    fn render(&self, frame: &mut Frame, area: Rect, label_area: Rect, state: HeaderButtonState) {
        let style = S::ButtonVisuals::style_for(state);
        frame.render_widget(Block::default().style(style), area);
        frame.render_widget(Paragraph::new(self.label).style(style), label_area);
    }

    fn state(&self, active_section: &str, selected: Option<ElementId>) -> HeaderButtonState {
        if selected == Some(self.inspect_id()) {
            HeaderButtonState::Selected
        } else if self.is_active(active_section) {
            HeaderButtonState::Active
        } else {
            HeaderButtonState::Idle
        }
    }

    fn is_active(&self, active_section: &str) -> bool {
        match self.activation {
            NavActivation::Product => active_section != "evals" && active_section != "cta",
            NavActivation::Section(section) => active_section == section,
            NavActivation::Never => false,
        }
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

    fn controls_label(&self) -> &'static str {
        self.controls
            .map(|relation| relation.target.path())
            .unwrap_or("none")
    }
}

impl<S: HeaderNavScope> InspectSpacing for HeaderButton<S> {
    fn spacing(&self) -> &Spacing {
        &Spacing::ZERO
    }

    fn spacing_mut(&mut self) -> &mut Spacing {
        unreachable!("header button style is inherited from its typed nav scope")
    }

    fn spacing_defaults(&self) -> Spacing {
        Spacing::ZERO
    }

    fn spacing_fields(&self) -> &'static [SpacingFieldSpec] {
        &[]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderButtonState {
    Idle,
    Active,
    Selected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignX {
    Left,
    Center,
    Right,
}

impl AlignX {
    const fn as_u16(self) -> u16 {
        match self {
            Self::Left => 0,
            Self::Center => 1,
            Self::Right => 2,
        }
    }

    const fn from_u16(value: u16) -> Self {
        match value {
            1 => Self::Center,
            2 => Self::Right,
            _ => Self::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignY {
    Top,
    Middle,
    Bottom,
}

impl AlignY {
    const fn as_u16(self) -> u16 {
        match self {
            Self::Top => 0,
            Self::Middle => 1,
            Self::Bottom => 2,
        }
    }

    const fn from_u16(value: u16) -> Self {
        match value {
            1 => Self::Middle,
            2 => Self::Bottom,
            _ => Self::Top,
        }
    }
}

#[derive(Clone, Copy)]
enum NavActivation {
    Product,
    Section(&'static str),
    Never,
}

#[derive(Clone, Copy)]
struct HeaderNavResolvedStyle {
    align_x: AlignX,
    align_y: AlignY,
    offset_y: u16,
    row_height: u16,
    button_padding_x: u16,
    button_padding_y: u16,
    gap_x: u16,
}

impl HeaderNavResolvedStyle {
    fn button_height(self) -> u16 {
        1_u16.saturating_add(self.button_padding_y.saturating_mul(2))
    }
}

struct HeaderNavLayout {
    row: Rect,
    button_rects: [Rect; 6],
}

fn default_spacing<S: HeaderNavScope>() -> Spacing {
    let mut spacing = Spacing::ZERO;
    spacing.size.width = S::ALIGN_X.as_u16();
    spacing.size.min_height = S::ALIGN_Y.as_u16();
    spacing.margin.top = S::OFFSET_Y;
    spacing.size.height = S::ROW_HEIGHT;
    spacing.padding.left = S::BUTTON_PADDING_X;
    spacing.padding.right = S::BUTTON_PADDING_X;
    spacing.padding.top = S::BUTTON_PADDING_Y;
    spacing.padding.bottom = S::BUTTON_PADDING_Y;
    spacing.gap.x = S::GAP_X;
    spacing
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_nav_row_alignment_drives_button_regions() {
        let mut nav = SiteHeaderNav::new();
        let area = Rect::new(0, 0, 80, 3);
        let mut regions = Vec::new();

        nav.collect_interactive_regions(area, &mut regions);
        let product = region(&regions, ElementId::NAV_PRODUCT);
        let nav_row = region(&regions, ElementId::HEADER_NAV);

        assert_eq!(product.x, 27);
        assert_eq!(product.y, 1);
        assert_eq!(product.width, 9);
        assert_eq!(nav_row.y, 1);
        assert_eq!(nav_row.width, 53);

        nav.handle_inspector_key(KeyCode::Left, 0);
        regions.clear();
        nav.collect_interactive_regions(area, &mut regions);

        let product = region(&regions, ElementId::NAV_PRODUCT);
        let nav_row = region(&regions, ElementId::HEADER_NAV);

        assert_eq!(nav_row.x, 13);
        assert_eq!(product.x, 13);
    }

    fn region(regions: &[InteractiveRegion], id: ElementId) -> Rect {
        regions
            .iter()
            .find(|region| region.id == id)
            .map(|region| region.rect)
            .unwrap()
    }
}
