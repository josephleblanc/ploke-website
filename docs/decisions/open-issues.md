# Open Issues

Track unresolved architecture and design issues that affect the production prototype path.

This file is for issues that should survive a single handoff. Keep small implementation TODOs in
code or the current run notes instead.

## Multi-Surface WebGL Resize

Status: open

Last touched: 2026-04-11

### Context

Multi-surface mode uses three independent WebGL terminal canvases:

- `#ploke-header`
- `#ploke-body`
- `#ploke-footer`

Browser resize can make a canvas CSS display size diverge from its WebGL backing-buffer size. The
visible result is squished or stretched terminal output.

`ratzilla 0.3.0` already checks `canvas.client_width/client_height` against `canvas.width/height`
during `WebGl2Backend::flush()`, but clean live resizing did not work reliably in this multi-canvas
CSS-grid setup.

### Tried

- Pre-flush each surface after `window.resize`.
- Directly set each canvas backing size from the surface container rect before draw.
- Clear the terminal after resize to force a full redraw.
- Use a `ResizeObserver` signal and an immediate second draw.

These either still squished, blacked out until refresh, or made the page unstable.

### Current Workaround

The current implementation treats resize as a settled rebuild:

- hide old canvases while resizing
- debounce `window.resize`
- invalidate old render loops with an epoch
- clear the three surface mounts
- recreate all three `WebGl2Backend` terminals at the settled container sizes

This avoids persistent squishing, but it is not true live terminal reflow.

### Known Tradeoffs

- Resize briefly blanks/rebuilds the multi-surface view.
- The implementation adds browser lifecycle complexity.
- Old RAF and forgotten listener closures may remain resident until page unload. They should not
  duplicate input dispatch because old RAF loops stop on epoch mismatch and old mouse/wheel
  listeners are attached to removed surface nodes.

### Options To Revisit

- Return production mode to one WebGL canvas.
- Use DOM/CSS header and footer with a WebGL body surface.
- Patch or upstream ratzilla/beamterm resize ordering.
- Move to newer ratzilla/beamterm APIs if they expose safer resize control.

### Current Decision

Keep the workaround temporarily so top-bar and content work can continue. Do not spend more time on
live multi-surface resize until the production architecture is clearer.
