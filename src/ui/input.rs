use std::cell::{Cell, RefCell};

use ratatui::layout::Rect;
use ratzilla::event::{KeyEvent, MouseEvent, MouseEventKind};

use crate::site::graph::{
    self, DynamicPrototypeNodeId, DynamicPrototypeNodeKind, PrototypeNodeId, UiNodeId,
};

pub type ElementId = UiNodeId;

impl ElementId {
    pub const BODY: Self = Self::BodyNode(graph::BODY);
    pub const HEADER: Self = Self::HeaderNode(graph::HEADER);
    pub const HEADER_NAV: Self = Self::HeaderNavNode(graph::HEADER_NAV);
    pub const FOOTER: Self = Self::FooterNode(graph::FOOTER);
    pub const SECTION_HERO: Self = Self::SectionNode(graph::SECTION_HERO);
    pub const SECTION_DEMO: Self = Self::SectionNode(graph::SECTION_DEMO);
    pub const SECTION_EXPLANATION: Self = Self::SectionNode(graph::SECTION_EXPLANATION);
    pub const SECTION_CTA: Self = Self::SectionNode(graph::SECTION_CTA);
    pub const STUDIES: Self = Self::PrototypeNode(PrototypeNodeId::Studies);
    pub const SESSION: Self = Self::PrototypeNode(PrototypeNodeId::Session);
    pub const NAV_PRODUCT: Self = Self::HeaderButtonNode(graph::NAV_PRODUCT);
    pub const NAV_DEMO: Self = Self::HeaderButtonNode(graph::NAV_DEMO);
    pub const NAV_EVALS: Self = Self::HeaderButtonNode(graph::NAV_EVALS);
    pub const NAV_GITHUB: Self = Self::HeaderButtonNode(graph::NAV_GITHUB);
    pub const NAV_LICENSE: Self = Self::HeaderButtonNode(graph::NAV_LICENSE);
    pub const NAV_CONTACT: Self = Self::HeaderButtonNode(graph::NAV_CONTACT);

    pub const fn study_card(index: u8) -> Self {
        Self::PrototypeNode(PrototypeNodeId::StudyCard(index))
    }

    pub const fn explanation_node(index: u8) -> Self {
        Self::PrototypeNode(PrototypeNodeId::Dynamic(DynamicPrototypeNodeId::new(
            DynamicPrototypeNodeKind::ExplanationNode,
            index as u16,
        )))
    }

    pub fn label(self) -> &'static str {
        self.path()
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[derive(Debug, Clone)]
pub enum InputEvent {
    Key(KeyEvent),
    Mouse(MouseEvent),
    Wheel(WheelEvent),
}

#[derive(Debug, Clone, Copy)]
pub struct WheelEvent {
    pub x: u16,
    pub y: u16,
    pub delta_y: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct InteractiveRegion {
    pub id: ElementId,
    pub rect: Rect,
    pub focusable: bool,
    pub scrollable: bool,
    pub primary: bool,
}

impl InteractiveRegion {
    pub const fn new(id: ElementId, rect: Rect) -> Self {
        Self {
            id,
            rect,
            focusable: false,
            scrollable: false,
            primary: false,
        }
    }

    pub const fn focusable(mut self) -> Self {
        self.focusable = true;
        self
    }

    pub const fn scrollable(mut self) -> Self {
        self.scrollable = true;
        self
    }

    pub const fn primary(mut self) -> Self {
        self.primary = true;
        self
    }

    pub fn contains(&self, x: u16, y: u16) -> bool {
        x >= self.rect.x
            && x < self.rect.x + self.rect.width
            && y >= self.rect.y
            && y < self.rect.y + self.rect.height
    }
}

pub trait InputTarget {
    fn collect_interactive_regions(&self, viewport: Rect, out: &mut Vec<InteractiveRegion>);
    fn handle_input(&mut self, event: InputEvent, target: Option<ElementId>);
}

#[derive(Default)]
pub struct InputRouter {
    viewport: Cell<Rect>,
    hovered: Cell<Option<ElementId>>,
    focused: Cell<Option<ElementId>>,
    regions: RefCell<Vec<InteractiveRegion>>,
}

impl InputRouter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_viewport(&self, viewport: Rect) {
        self.viewport.set(viewport);
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn viewport(&self) -> Rect {
        self.viewport.get()
    }

    pub fn handle_input(&self, target: &mut dyn InputTarget, event: InputEvent) {
        let viewport = self.viewport.get();
        self.dispatch_input(target, event, viewport, CoordinateMode::BrowserWindow);
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn handle_input_in_cells(
        &self,
        target: &mut dyn InputTarget,
        viewport: Rect,
        event: InputEvent,
    ) {
        self.viewport.set(viewport);
        self.dispatch_input(target, event, viewport, CoordinateMode::LocalCells);
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn handle_input_in_pixels(
        &self,
        target: &mut dyn InputTarget,
        viewport: Rect,
        event: InputEvent,
        pixel_width: f64,
        pixel_height: f64,
    ) {
        self.viewport.set(viewport);
        self.dispatch_input(
            target,
            event,
            viewport,
            CoordinateMode::LocalPixels {
                width: pixel_width,
                height: pixel_height,
            },
        );
    }

    fn dispatch_input(
        &self,
        target: &mut dyn InputTarget,
        event: InputEvent,
        viewport: Rect,
        coordinates: CoordinateMode,
    ) {
        if viewport.width == 0 || viewport.height == 0 {
            return;
        }

        let mut regions = self.regions.borrow_mut();
        regions.clear();
        target.collect_interactive_regions(viewport, &mut regions);

        match event {
            InputEvent::Key(key_event) => {
                let event_target = self.focused.get().or_else(|| primary_region(&regions));
                target.handle_input(InputEvent::Key(key_event), event_target);
            }
            InputEvent::Mouse(mouse_event) => {
                let (x, y) = terminal_position(viewport, mouse_event.x, mouse_event.y, coordinates);
                let hovered = region_at(&regions, x, y);
                self.hovered.set(hovered);

                // WebGl2Backend can handle browser-style text selection on its own. Keep router
                // focus assignment conservative so future drag/selection gestures do not turn into
                // accidental focus changes or click activations in prototypes.
                if mouse_event.event == MouseEventKind::Pressed {
                    if let Some(region) = hovered.and_then(|id| find_region(&regions, id)) {
                        if region.focusable {
                            self.focused.set(Some(region.id));
                        }
                    }
                }

                target.handle_input(
                    InputEvent::Mouse(MouseEvent {
                        x: u32::from(x),
                        y: u32::from(y),
                        ..mouse_event
                    }),
                    hovered,
                );
            }
            InputEvent::Wheel(wheel_event) => {
                let (x, y) = terminal_position(
                    viewport,
                    u32::from(wheel_event.x),
                    u32::from(wheel_event.y),
                    coordinates,
                );
                let wheel_event = WheelEvent {
                    x,
                    y,
                    ..wheel_event
                };
                let hovered = region_at(&regions, wheel_event.x, wheel_event.y)
                    .and_then(|id| find_region(&regions, id))
                    .filter(|region| region.scrollable)
                    .map(|region| region.id);
                let focused = self
                    .focused
                    .get()
                    .and_then(|id| find_region(&regions, id))
                    .filter(|region| region.scrollable)
                    .map(|region| region.id);
                let primary = primary_scroll_region(&regions);
                let event_target = hovered.or(focused).or(primary);

                if hovered.is_some() {
                    self.hovered.set(hovered);
                }

                target.handle_input(InputEvent::Wheel(wheel_event), event_target);
            }
        }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[derive(Debug, Clone, Copy)]
enum CoordinateMode {
    BrowserWindow,
    LocalCells,
    LocalPixels { width: f64, height: f64 },
}

fn region_at(regions: &[InteractiveRegion], x: u16, y: u16) -> Option<ElementId> {
    let mut best: Option<(u32, usize, ElementId)> = None;
    for (index, region) in regions.iter().enumerate() {
        if !region.contains(x, y) {
            continue;
        }
        let area = u32::from(region.rect.width) * u32::from(region.rect.height);
        match best {
            None => best = Some((area, index, region.id)),
            Some((best_area, best_index, _))
                if area < best_area || (area == best_area && index > best_index) =>
            {
                best = Some((area, index, region.id));
            }
            _ => {}
        }
    }
    best.map(|(_, _, id)| id)
}

fn find_region(regions: &[InteractiveRegion], id: ElementId) -> Option<InteractiveRegion> {
    regions.iter().find(|region| region.id == id).copied()
}

fn primary_region(regions: &[InteractiveRegion]) -> Option<ElementId> {
    regions
        .iter()
        .find(|region| region.primary)
        .map(|region| region.id)
}

fn primary_scroll_region(regions: &[InteractiveRegion]) -> Option<ElementId> {
    regions
        .iter()
        .find(|region| region.primary && region.scrollable)
        .map(|region| region.id)
}

fn terminal_position(
    viewport: Rect,
    raw_x: u32,
    raw_y: u32,
    coordinates: CoordinateMode,
) -> (u16, u16) {
    match coordinates {
        CoordinateMode::LocalCells => {
            return (
                raw_x.min(u32::from(viewport.width.saturating_sub(1))) as u16,
                raw_y.min(u32::from(viewport.height.saturating_sub(1))) as u16,
            );
        }
        CoordinateMode::LocalPixels { width, height } => {
            return pixel_to_cell(viewport, raw_x as f64, raw_y as f64, width, height);
        }
        CoordinateMode::BrowserWindow => {}
    }

    #[cfg(target_arch = "wasm32")]
    {
        return browser_pixel_to_cell(viewport, raw_x, raw_y);
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = viewport;
        (
            raw_x.min(u16::MAX as u32) as u16,
            raw_y.min(u16::MAX as u32) as u16,
        )
    }
}

#[cfg(target_arch = "wasm32")]
fn browser_pixel_to_cell(viewport: Rect, raw_x: u32, raw_y: u32) -> (u16, u16) {
    let Some(window) = web_sys::window() else {
        return (0, 0);
    };
    let width_px = window
        .inner_width()
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0)
        .max(1.0);
    let height_px = window
        .inner_height()
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0)
        .max(1.0);

    pixel_to_cell(viewport, raw_x as f64, raw_y as f64, width_px, height_px)
}

fn pixel_to_cell(
    viewport: Rect,
    raw_x: f64,
    raw_y: f64,
    pixel_width: f64,
    pixel_height: f64,
) -> (u16, u16) {
    let width_px = pixel_width.max(1.0);
    let height_px = pixel_height.max(1.0);
    let x = ((raw_x / width_px) * f64::from(viewport.width))
        .floor()
        .clamp(0.0, f64::from(viewport.width.saturating_sub(1))) as u16;
    let y = ((raw_y / height_px) * f64::from(viewport.height))
        .floor()
        .clamp(0.0, f64::from(viewport.height.saturating_sub(1))) as u16;

    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::site::graph::{SECTION_DEMO, SECTION_EXPLANATION};
    use ratzilla::event::{MouseButton, MouseEvent, MouseEventKind};

    #[derive(Default)]
    struct TestTarget {
        regions: Vec<InteractiveRegion>,
        last_target: Option<ElementId>,
        event_count: usize,
    }

    impl InputTarget for TestTarget {
        fn collect_interactive_regions(&self, _viewport: Rect, out: &mut Vec<InteractiveRegion>) {
            out.extend(self.regions.iter().copied());
        }

        fn handle_input(&mut self, _event: InputEvent, target: Option<ElementId>) {
            self.last_target = target;
            self.event_count += 1;
        }
    }

    #[test]
    fn region_at_prefers_smallest_containing_region() {
        let regions = vec![
            InteractiveRegion::new(ElementId::BODY, Rect::new(0, 0, 120, 40)),
            InteractiveRegion::new(
                ElementId::SectionNode(SECTION_EXPLANATION),
                Rect::new(10, 8, 80, 24),
            ),
            InteractiveRegion::new(
                ElementId::PrototypeNode(PrototypeNodeId::StudyCard(0)),
                Rect::new(24, 16, 3, 3),
            ),
        ];

        assert_eq!(
            region_at(&regions, 25, 17),
            Some(ElementId::PrototypeNode(PrototypeNodeId::StudyCard(0)))
        );
        assert_eq!(
            region_at(&regions, 15, 10),
            Some(ElementId::SectionNode(SECTION_EXPLANATION))
        );
        assert_eq!(region_at(&regions, 2, 2), Some(ElementId::BODY));
    }

    #[test]
    fn region_at_breaks_same_size_ties_by_latest_region() {
        let regions = vec![
            InteractiveRegion::new(ElementId::SectionNode(SECTION_DEMO), Rect::new(5, 5, 6, 4)),
            InteractiveRegion::new(
                ElementId::SectionNode(SECTION_EXPLANATION),
                Rect::new(5, 5, 6, 4),
            ),
        ];

        assert_eq!(
            region_at(&regions, 6, 6),
            Some(ElementId::SectionNode(SECTION_EXPLANATION))
        );
    }

    #[test]
    fn local_pixel_mapping_uses_surface_bounds() {
        let viewport = Rect::new(0, 0, 100, 10);

        assert_eq!(pixel_to_cell(viewport, 0.0, 0.0, 500.0, 50.0), (0, 0));
        assert_eq!(pixel_to_cell(viewport, 250.0, 25.0, 500.0, 50.0), (50, 5));
        assert_eq!(pixel_to_cell(viewport, 900.0, 90.0, 500.0, 50.0), (99, 9));
    }

    #[test]
    fn local_cell_mapping_clamps_to_viewport() {
        let viewport = Rect::new(0, 0, 12, 3);

        assert_eq!(
            terminal_position(viewport, 99, 99, CoordinateMode::LocalCells),
            (11, 2)
        );
    }

    #[test]
    fn handle_input_in_pixels_ignores_mouse_when_viewport_is_zero() {
        let router = InputRouter::new();
        let mut target = TestTarget {
            regions: vec![InteractiveRegion::new(ElementId::BODY, Rect::new(0, 0, 20, 10))
                .focusable()
                .primary()],
            ..Default::default()
        };

        router.handle_input_in_pixels(
            &mut target,
            Rect::default(),
            InputEvent::Mouse(MouseEvent {
                button: MouseButton::Left,
                event: MouseEventKind::Pressed,
                x: 5,
                y: 5,
                ctrl: false,
                alt: false,
                shift: false,
            }),
            200.0,
            100.0,
        );

        assert_eq!(target.event_count, 0);
        assert_eq!(target.last_target, None);
    }

    #[test]
    fn handle_input_in_pixels_routes_mouse_when_viewport_is_initialized() {
        let router = InputRouter::new();
        let mut target = TestTarget {
            regions: vec![InteractiveRegion::new(ElementId::BODY, Rect::new(0, 0, 20, 10))
                .focusable()
                .primary()],
            ..Default::default()
        };

        router.handle_input_in_pixels(
            &mut target,
            Rect::new(0, 0, 20, 10),
            InputEvent::Mouse(MouseEvent {
                button: MouseButton::Left,
                event: MouseEventKind::Pressed,
                x: 5,
                y: 5,
                ctrl: false,
                alt: false,
                shift: false,
            }),
            200.0,
            100.0,
        );

        assert_eq!(target.event_count, 1);
        assert_eq!(target.last_target, Some(ElementId::BODY));
    }
}
