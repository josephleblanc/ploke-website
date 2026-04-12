# Multi-surface zero-copy review

Scope: `src/main.rs`, `src/site/app.rs`, `src/site/components/header_nav.rs`, `src/site/surface.rs`, `src/ui/input.rs`, plus the inspector/render helpers they call.

## Hot paths

- `SiteApp::render` / `SiteApp::render_surface` in `src/site/app.rs` drive the per-frame render path.
- `HeaderNav::render`, `HeaderNav::spans`, and `HeaderButton::span` in `src/site/components/header_nav.rs` are the hottest obvious string-building path in the browser site.
- `HomePage::render` -> `render_scrolled_sections` -> `render_section` in `src/site/pages/home.rs` and `src/site/components/section.rs` is the body render path.
- `render_footer` in `src/site/components/footer.rs` is a small but repeated allocation site.
- `InputRouter::dispatch_input` in `src/ui/input.rs` is the per-event input path and is mostly allocation-free by design.
- `run_multi_surface_site`, `start_multi_surface_terminals`, `draw_surface`, and `register_surface_rebuild_on_resize` in `src/main.rs` are the multi-surface lifecycle and resize path.

## Observed allocation and clone sites

- `HeaderNav::spans` allocates a `Vec<Span<'static>>` every render and uses `Span::raw(" ".repeat(...))` for inter-button gaps.
- `HeaderButton::span` builds a new padded `String` with `format!` plus two `" ".repeat(...)` calls on every render.
- `render_footer` allocates `String` with `to_owned()` / `format!` every frame for the scroll/progress label.
- `render_section` allocates `".".repeat(area.width as usize)` for the separator line.
- `render_spacing_inspector` allocates `Vec<Line>`, uses `to_owned()`, `format!`, and `to_string()` repeatedly while the inspector is open.
- `set_document_class` in `src/main.rs` allocates with `to_string`, `format!`, and `collect::<Vec<_>>()` during resize handling.
- `snapshot_runtime_animation` in `src/main.rs` uses `format!` and `String::push_str`; not hot for browser rendering, but still allocation-heavy.
- `strip_prototype_args` clones `String`s, but this is CLI-only and not part of the browser hot path.

## Listener / rebuild lifecycle concerns

- `register_multi_surface_key_events`, `register_surface_mouse_events`, `register_surface_wheel_events`, `register_wheel_events`, and the resize listener all use `Closure::forget()` in `src/main.rs`. That is normal for long-lived DOM handlers, but it means the captured allocations live until page unload.
- `register_surface_rebuild_on_resize` recreates three terminals on each settled resize. That is the largest churn point in the multi-surface browser path: new `WebGl2Backend`, new `Terminal`, new closures, new `Rc` clones, and a fresh `clear_surface_mounts()` cycle.
- `draw_surface` keeps an `Rc<RefCell<Option<Closure<_>>>>` recursion chain per surface. The epoch guard prevents stale loops from continuing, but old closure allocations can remain resident until unload.
- `InputRouter::regions` in `src/ui/input.rs` is a good pattern: it reuses one `Vec<InteractiveRegion>` via `clear()` instead of allocating per event.

## Severity / impact

- High: `src/main.rs::register_surface_rebuild_on_resize` and `start_multi_surface_terminals` rebuild the entire multi-surface stack on resize. This is the biggest source of browser-side allocation churn and can keep stale closures alive longer than ideal.
- High: `src/site/components/header_nav.rs::HeaderNav::render` / `HeaderButton::span` allocate every frame in the most visible chrome element.
- Medium: `src/site/components/footer.rs::render_footer`, `src/site/components/section.rs::render_section`, and `src/site/inspector.rs::render_spacing_inspector` allocate on render, but they are lower frequency or lower impact than the header/nav path.
- Low: CLI-only helpers and snapshot formatting in `src/main.rs` are allocation-heavy but not relevant to steady-state browser rendering.

## Cleanup recommendations

1. Cache header-nav layout data in `HeaderNav` and stop building padded labels with `format!` / `" ".repeat(...)` every frame. Use precomputed `Span`s or a small render cache keyed by spacing/state changes.
2. Replace the resize teardown/recreate flow with in-place canvas/backend resize if the backend can support it. If not, keep the rebuild, but make the listener lifecycle explicit and minimize per-rebuild captured state.
3. Replace `set_document_class` string reconstruction with DOM class-list operations if available, or at least avoid the `Vec` collect/join path on resize.
4. Reduce inspector string churn only if the inspector becomes a primary interaction path; it is currently less urgent than header-nav and resize.
5. Keep the `InputRouter` reuse pattern intact. It is already the right shape for zero-copy event dispatch.

## Bottom line

The browser path is mostly fine in the input router and layout plumbing, but the header nav and resize rebuild path still do visible allocation work every frame / every resize. If we want to tighten zero-copy behavior, those are the first two places to flatten.
