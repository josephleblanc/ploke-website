# Explanation Click Path Assessment

Status: `active`
Date: `2026-04-13`

## Bottom Line

The live regression is most likely upstream of explanation selection: browser event capture on the multi-surface body element, or browser-to-local coordinate translation. App-side explanation-node handling is already proven.

Recent commit trace points the same way:
- `1314ac9` introduced the multi-surface terminal site spike and the browser coordinate helpers.
- `69ece1a` added the resize/rebuild plumbing around the multi-surface surfaces.
- `852fecc` later changed explanation rendering/layout, but not the browser input path.

## Likely Failure Points

1. Browser event capture on the body surface.
   The live listeners are attached in [src/main.rs](/home/brasides/code/ploke-dev/src/main.rs:653) around `register_surface_mouse_events(...)` and depend on the mount element staying stable across resize/rebuild. If the event is landing on a different DOM target, or the canvas/mount gets swapped under us, clicks can miss before they ever reach the router.

2. Browser-to-local coordinate conversion.
   The mouse path uses `offset_x/offset_y` with a `client_x/client_y` fallback in [src/main.rs](/home/brasides/code/ploke-dev/src/main.rs:771) (`local_event_x`, `local_event_y`, `local_event_coord`). If the browser target or bounding rect is not what we expect at click time, the derived local pixels will drift.

3. Surface-local pixel-to-cell mapping.
   This stage is probably fine in isolation, but it is only covered by pure math tests. The live browser path still needs proof that `rect.width()/rect.height()` and `router.viewport()` match the rendered surface at the moment of the click.

4. Region collection / target resolution.
   This stage looks solid. [src/ui/input.rs](/home/brasides/code/ploke-dev/src/ui/input.rs:255) now prefers the smallest containing region, and the explanation graph emits node regions in the current layout. The router can resolve a clicked explanation node once the right cell is produced.

5. App-side explanation click handling.
   This is already proven. [src/site/pages/home.rs](/home/brasides/code/ploke-dev/src/site/pages/home.rs:197) maps pressed mouse events with an explanation-node target into `selected_node`, and [src/site/app.rs](/home/brasides/code/ploke-dev/src/site/app.rs:219) routes the explanation section into inspector/state handling.

## Proven By Tests

- [`region_at_prefers_smallest_containing_region`](../../../../src/ui/input.rs#L372) and [`region_at_breaks_same_size_ties_by_latest_region`](../../../../src/ui/input.rs#L397) prove region resolution prefers the smallest overlapping hitbox.
- [`local_pixel_mapping_uses_surface_bounds`](../../../../src/ui/input.rs#L413) proves the pixel-to-cell math works for fixed dimensions.
- [`local_cell_mapping_clamps_to_viewport`](../../../../src/ui/input.rs#L422) proves local-cell input is clamped safely.
- [`explanation_node_click_updates_selected_node`](../../../../src/site/app.rs#L452) proves the app-side explanation selection path works once a pressed target id arrives.

## Not Yet Proven

- A real browser `mousedown` on the multi-surface body element reaches the intended listener.
- The event is normalized against the correct live DOM rect after multi-surface rebuild/resize.
- The browser-local coordinate basis matches the current rendered surface in wasm.
- The same live path still works after the surfaces are re-mounted.

## Recommended Instrumentation / Tests

- Log one end-to-end click through the live multi-surface path: raw browser coords, event target, mount rect, derived local pixels, router viewport, resolved region id, final `selected_node`.
- Add a focused test for browser-to-local conversion using representative `offset_*` and `client_*` cases.
- Add a surface-input integration test that exercises the body surface path, not just direct app-state mutation.
- Add a resize/rebuild click repro if the listener lifetime remains suspect.

## Next Actions

1. Instrument the live browser click path before changing explanation logic again.
2. Add a test that exercises the same multi-surface body-surface input path the browser uses.
3. If the live click path is correct, then revisit selection paint-order separately; that is a visual overlap issue, not the click regression itself.
