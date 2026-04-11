use std::{io, time::Duration};

use ratatui::{layout::Rect, Frame};

use crate::ui::input::{ElementId, InputEvent, InteractiveRegion};

pub struct RenderContext<'a, D> {
    pub data: &'a D,
    pub elapsed: Duration,
}

pub trait Pane<D> {
    fn render(&self, frame: &mut Frame, area: Rect, ctx: &RenderContext<'_, D>);
}

pub trait TimedPane<D>: Pane<D> {
    fn render_timed(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &RenderContext<'_, D>,
        _elapsed: Duration,
    ) {
        self.render(frame, area, ctx);
    }
}

pub trait Prototype {
    fn name(&self) -> &'static str;
    fn render(&self, frame: &mut Frame, elapsed: Duration);
    fn render_pane(
        &self,
        frame: &mut Frame,
        full_viewport: Rect,
        pane_id: &str,
        elapsed: Duration,
    ) -> io::Result<()>;
    fn pane_rect(&self, full_viewport: Rect, pane_id: &str) -> Option<Rect>;
    fn collect_interactive_regions(&self, _viewport: Rect, _out: &mut Vec<InteractiveRegion>) {}
    fn handle_input(&self, _event: InputEvent, _target: Option<ElementId>) {}
}
