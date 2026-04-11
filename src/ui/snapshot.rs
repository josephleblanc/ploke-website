use std::{io, time::Duration};

use ratatui::{backend::TestBackend, buffer::Buffer, Frame, Terminal};

use crate::ui::contracts::Prototype;

#[allow(dead_code)]
pub fn snapshot_full(
    prototype: &dyn Prototype,
    width: u16,
    height: u16,
    elapsed: Duration,
) -> io::Result<String> {
    render_to_string(width, height, |frame| prototype.render(frame, elapsed))
}

pub fn snapshot_frame<F>(width: u16, height: u16, render: F) -> io::Result<String>
where
    F: FnOnce(&mut Frame),
{
    render_to_string(width, height, render)
}

#[allow(dead_code)]
pub fn snapshot_pane(
    prototype: &dyn Prototype,
    width: u16,
    height: u16,
    pane_id: &str,
    elapsed: Duration,
) -> io::Result<String> {
    let full_viewport = ratatui::layout::Rect::new(0, 0, width, height);
    let rect = prototype.pane_rect(full_viewport, pane_id).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "unknown pane id for prototype {}: {pane_id}",
                prototype.name()
            ),
        )
    })?;

    let mut render_result = Ok(());
    let output = render_to_string(rect.width, rect.height, |frame| {
        render_result = prototype.render_pane(frame, full_viewport, pane_id, elapsed);
    })?;
    render_result?;
    Ok(output)
}

#[allow(dead_code)]
pub fn snapshot_animation(
    prototype: &dyn Prototype,
    width: u16,
    height: u16,
    pane_id: &str,
    frames: &[Duration],
) -> io::Result<String> {
    let mut output = String::new();
    for (index, elapsed) in frames.iter().enumerate() {
        if index > 0 {
            output.push('\n');
        }
        output.push_str(&format!(
            "=== {}:{} @ {}ms ===\n",
            prototype.name(),
            pane_id,
            elapsed.as_millis()
        ));
        output.push_str(&snapshot_pane(prototype, width, height, pane_id, *elapsed)?);
    }
    Ok(output)
}

pub fn parse_u16_arg(value: Option<&String>, name: &str) -> io::Result<u16> {
    value
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, format!("missing {name}")))?
        .parse::<u16>()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, format!("invalid {name}")))
}

pub fn parse_frame_list(value: Option<&String>) -> io::Result<Vec<Duration>> {
    let value =
        value.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing frame list"))?;
    value
        .split(',')
        .map(|part| {
            part.parse::<u64>()
                .map(Duration::from_millis)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid frame list"))
        })
        .collect()
}

fn render_to_string<F>(width: u16, height: u16, render: F) -> io::Result<String>
where
    F: FnOnce(&mut Frame),
{
    let backend = TestBackend::new(width, height);
    let mut terminal =
        Terminal::new(backend).expect("test backend terminal initialization is infallible");
    terminal
        .draw(render)
        .expect("test backend draw is infallible");
    Ok(buffer_to_plain_string(terminal.backend().buffer()))
}

fn buffer_to_plain_string(buffer: &Buffer) -> String {
    let mut lines = Vec::with_capacity(buffer.area.height as usize);
    for row in 0..buffer.area.height {
        let mut line = String::with_capacity(buffer.area.width as usize);
        for col in 0..buffer.area.width {
            line.push_str(buffer[(col, row)].symbol());
        }
        while line.ends_with(' ') {
            line.pop();
        }
        lines.push(line);
    }
    format!("{}\n", lines.join("\n"))
}
