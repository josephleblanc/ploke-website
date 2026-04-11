use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    widgets::Block,
    Frame,
};

use ratzilla::event::KeyCode;

use crate::{
    site::{
        inspector::{self, InspectorHeader},
        spacing::{InspectSpacing, Spacing, SpacingField, SpacingFieldSpec},
    },
    ui::{chrome::outer_shell_block, input::ElementId},
};

const DEFAULT_HEADER_HEIGHT: u16 = 3;
const DEFAULT_FOOTER_HEIGHT: u16 = 3;
const CHROME_HEIGHT_FIELDS: &[SpacingFieldSpec] =
    &[SpacingFieldSpec::new(SpacingField::Height, "height", 1, 8)];

pub struct SiteShell {
    header: ShellChromeSlot,
    footer: ShellChromeSlot,
}

impl SiteShell {
    pub fn new() -> Self {
        Self {
            header: ShellChromeSlot::new(ElementId::HEADER, "Header", DEFAULT_HEADER_HEIGHT),
            footer: ShellChromeSlot::new(ElementId::FOOTER, "Footer", DEFAULT_FOOTER_HEIGHT),
        }
    }

    pub fn outer_block(&self) -> Block<'static> {
        outer_shell_block()
    }

    pub fn layout(&self, viewport: Rect) -> SiteLayout {
        let inner = self.outer_block().inner(viewport);
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(self.header.spacing.size.height),
                Constraint::Min(12),
                Constraint::Length(self.footer.spacing.size.height),
            ])
            .split(inner);

        SiteLayout {
            shell: inner,
            header: vertical[0],
            body: vertical[1],
            footer: vertical[2],
        }
    }

    pub fn property_count(&self, selected: ElementId) -> usize {
        self.slot(selected)
            .map(inspector::spacing_property_count)
            .unwrap_or(0)
    }

    pub fn handle_inspector_key(
        &mut self,
        selected: ElementId,
        key: KeyCode,
        selected_property: usize,
    ) {
        if let Some(slot) = self.slot_mut(selected) {
            inspector::handle_spacing_key(slot, key, selected_property);
        }
    }

    pub fn render_inspector(
        &self,
        frame: &mut Frame,
        area: Rect,
        selected: ElementId,
        selected_property: usize,
    ) {
        let Some(slot) = self.slot(selected) else {
            return;
        };

        inspector::render_spacing_inspector(
            frame,
            area,
            InspectorHeader {
                id: slot.id,
                element: slot.label,
                relation_label: None,
            },
            slot,
            selected_property,
        );
    }

    fn slot(&self, selected: ElementId) -> Option<&ShellChromeSlot> {
        match selected {
            ElementId::HEADER => Some(&self.header),
            ElementId::FOOTER => Some(&self.footer),
            _ => None,
        }
    }

    fn slot_mut(&mut self, selected: ElementId) -> Option<&mut ShellChromeSlot> {
        match selected {
            ElementId::HEADER => Some(&mut self.header),
            ElementId::FOOTER => Some(&mut self.footer),
            _ => None,
        }
    }
}

impl Default for SiteShell {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SiteLayout {
    pub shell: Rect,
    pub header: Rect,
    pub body: Rect,
    pub footer: Rect,
}

struct ShellChromeSlot {
    id: ElementId,
    label: &'static str,
    spacing: Spacing,
    defaults: Spacing,
}

impl ShellChromeSlot {
    fn new(id: ElementId, label: &'static str, default_height: u16) -> Self {
        let defaults = Spacing::fixed_height(default_height);
        Self {
            id,
            label,
            spacing: defaults,
            defaults,
        }
    }
}

impl InspectSpacing for ShellChromeSlot {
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
        CHROME_HEIGHT_FIELDS
    }
}
