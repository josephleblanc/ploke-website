use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spacing {
    pub margin: Edges,
    pub padding: Edges,
    pub gap: Gap,
    pub size: SizeHints,
}

impl Spacing {
    pub const ZERO: Self = Self {
        margin: Edges::ZERO,
        padding: Edges::ZERO,
        gap: Gap::ZERO,
        size: SizeHints::ZERO,
    };

    pub const fn nav_button() -> Self {
        Self {
            padding: Edges {
                left: 1,
                right: 1,
                ..Edges::ZERO
            },
            gap: Gap { x: 1, y: 0 },
            ..Self::ZERO
        }
    }

    pub const fn fixed_height(height: u16) -> Self {
        Self {
            size: SizeHints {
                height,
                ..SizeHints::ZERO
            },
            ..Self::ZERO
        }
    }

    pub const fn get(self, field: SpacingField) -> u16 {
        match field {
            SpacingField::MarginTop => self.margin.top,
            SpacingField::MarginRight => self.margin.right,
            SpacingField::MarginBottom => self.margin.bottom,
            SpacingField::MarginLeft => self.margin.left,
            SpacingField::MarginX => self.margin.left,
            SpacingField::MarginY => self.margin.top,
            SpacingField::PaddingTop => self.padding.top,
            SpacingField::PaddingRight => self.padding.right,
            SpacingField::PaddingBottom => self.padding.bottom,
            SpacingField::PaddingLeft => self.padding.left,
            SpacingField::PaddingX => self.padding.left,
            SpacingField::PaddingY => self.padding.top,
            SpacingField::GapX => self.gap.x,
            SpacingField::GapY => self.gap.y,
            SpacingField::Width => self.size.width,
            SpacingField::Height => self.size.height,
            SpacingField::MinWidth => self.size.min_width,
            SpacingField::MinHeight => self.size.min_height,
            SpacingField::MaxWidth => self.size.max_width,
            SpacingField::MaxHeight => self.size.max_height,
        }
    }

    pub fn set(&mut self, field: SpacingField, value: u16) {
        match field {
            SpacingField::MarginTop => self.margin.top = value,
            SpacingField::MarginRight => self.margin.right = value,
            SpacingField::MarginBottom => self.margin.bottom = value,
            SpacingField::MarginLeft => self.margin.left = value,
            SpacingField::MarginX => {
                self.margin.left = value;
                self.margin.right = value;
            }
            SpacingField::MarginY => {
                self.margin.top = value;
                self.margin.bottom = value;
            }
            SpacingField::PaddingTop => self.padding.top = value,
            SpacingField::PaddingRight => self.padding.right = value,
            SpacingField::PaddingBottom => self.padding.bottom = value,
            SpacingField::PaddingLeft => self.padding.left = value,
            SpacingField::PaddingX => {
                self.padding.left = value;
                self.padding.right = value;
            }
            SpacingField::PaddingY => {
                self.padding.top = value;
                self.padding.bottom = value;
            }
            SpacingField::GapX => self.gap.x = value,
            SpacingField::GapY => self.gap.y = value,
            SpacingField::Width => self.size.width = value,
            SpacingField::Height => self.size.height = value,
            SpacingField::MinWidth => self.size.min_width = value,
            SpacingField::MinHeight => self.size.min_height = value,
            SpacingField::MaxWidth => self.size.max_width = value,
            SpacingField::MaxHeight => self.size.max_height = value,
        }
    }

    pub fn adjust(&mut self, spec: SpacingFieldSpec, delta: i16) {
        let current = self.get(spec.field);
        let next = if delta.is_negative() {
            current.saturating_sub(delta.unsigned_abs())
        } else {
            current.saturating_add(delta as u16)
        };
        self.set(spec.field, next.clamp(spec.min, spec.max));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edges {
    pub top: u16,
    pub right: u16,
    pub bottom: u16,
    pub left: u16,
}

impl Edges {
    pub const ZERO: Self = Self {
        top: 0,
        right: 0,
        bottom: 0,
        left: 0,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gap {
    pub x: u16,
    pub y: u16,
}

impl Gap {
    pub const ZERO: Self = Self { x: 0, y: 0 };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SizeHints {
    pub width: u16,
    pub height: u16,
    pub min_width: u16,
    pub min_height: u16,
    pub max_width: u16,
    pub max_height: u16,
}

impl SizeHints {
    pub const ZERO: Self = Self {
        width: 0,
        height: 0,
        min_width: 0,
        min_height: 0,
        max_width: 0,
        max_height: 0,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum SpacingField {
    MarginTop,
    MarginRight,
    MarginBottom,
    MarginLeft,
    MarginX,
    MarginY,
    PaddingTop,
    PaddingRight,
    PaddingBottom,
    PaddingLeft,
    PaddingX,
    PaddingY,
    GapX,
    GapY,
    Width,
    Height,
    MinWidth,
    MinHeight,
    MaxWidth,
    MaxHeight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpacingFieldSpec {
    pub field: SpacingField,
    pub label: &'static str,
    pub min: u16,
    pub max: u16,
}

impl SpacingFieldSpec {
    pub const fn new(field: SpacingField, label: &'static str, min: u16, max: u16) -> Self {
        Self {
            field,
            label,
            min,
            max,
        }
    }
}

pub trait InspectSpacing {
    fn spacing(&self) -> &Spacing;
    fn spacing_mut(&mut self) -> &mut Spacing;
    fn spacing_defaults(&self) -> Spacing;
    fn spacing_fields(&self) -> &'static [SpacingFieldSpec];

    fn spacing_property_count(&self) -> usize {
        self.spacing_fields().len()
    }

    fn spacing_property(&self, index: usize) -> Option<SpacingPropertyView> {
        let spec = *self.spacing_fields().get(index)?;
        Some(SpacingPropertyView {
            spec,
            value: self.spacing().get(spec.field),
            default: self.spacing_defaults().get(spec.field),
        })
    }

    fn adjust_spacing_property(&mut self, index: usize, delta: i16) {
        if let Some(spec) = self.spacing_fields().get(index).copied() {
            self.spacing_mut().adjust(spec, delta);
        }
    }

    fn reset_spacing_property(&mut self, index: usize) {
        if let Some(spec) = self.spacing_fields().get(index).copied() {
            let default = self.spacing_defaults().get(spec.field);
            self.spacing_mut().set(spec.field, default);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpacingPropertyView {
    pub spec: SpacingFieldSpec,
    pub value: u16,
    pub default: u16,
}
