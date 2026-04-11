# Handoff: Production Site Runtime Direction

Date: `2026-04-11`

## Current Objective

After compaction, implement the production-directed website architecture using **Option C**:

```text
SiteApp becomes the primary runtime.
Old prototypes become explicit dev/experiment mode.
```

The user wants to shift focus away from evolving `page_sections_v1` as a prototype and toward the version we expect to use in production. The initial production site should preserve the current placeholder structure from `page_sections_v1`:

- header
- scrolling one-page sections
- footer
- later: dev inspector for spacing/size controls

But it should be implemented with production-shaped app/page/component infrastructure, not as another ad hoc prototype.

## Current Code State

Important recent changes already completed:

- Internal interactive ids were converted from string ids to typed `ElementId`.
- `Prototype::handle_input` now receives `Option<ElementId>`.
- Header buttons in `page_sections_v1` are concrete `HeaderButton` structs inside `HeaderNav`.
- All header buttons are inspectable in `page_sections_v1`.

Changed files from prior work:

- `src/ui/input.rs`
- `src/ui/contracts.rs`
- `src/ui/prototypes/page_sections_v1.rs`
- `src/ui/prototypes/bar_chart_studies_v1.rs`
- `src/ui/prototypes/hero_llm_session_playback_v1.rs`

The current `main.rs` still runs everything through the prototype system:

```rust
Rc<dyn ui::contracts::Prototype>
```

and resolves a prototype by default via `default_prototype_name()`.

## Direction To Implement

Do **not** implement `PrototypeV2` as the primary path.

Instead, introduce a production site module and make it the default runtime:

```text
src/site/
  mod.rs
  app.rs
  route.rs
  data.rs
  shell.rs
  pages/
    mod.rs
    home.rs
  components/
    mod.rs
    header_nav.rs
    footer.rs
    section.rs
```

The exact module split can be smaller at first, but the architecture should be production-directed:

```rust
pub struct SiteApp {
    route: Route,
    home: HomePage,
    shell: SiteShell,
    // later:
    // input: SiteInputState,
    // inspector: DevInspector,
}
```

Use ordinary mutable state inside the production app:

```rust
impl SiteApp {
    pub fn render(&mut self, frame: &mut Frame, elapsed: Duration);
    pub fn collect_interactive_regions(&self, viewport: Rect, out: &mut Vec<InteractiveRegion>);
    pub fn handle_input(&mut self, event: InputEvent, target: Option<ElementId>);
}
```

Avoid spreading `Cell`/`RefCell` through production components. It is acceptable for the browser callback boundary to use:

```rust
Rc<RefCell<Runtime>>
```

but the app/component internals should use normal mutable fields.

## Runtime Shape

Add a runtime enum or equivalent wrapper in `main.rs` or a new module:

```rust
enum Runtime {
    Site(SiteApp),
    Prototype(Box<dyn Prototype>),
}
```

The runtime should expose:

```rust
fn render(&mut self, frame: &mut Frame, elapsed: Duration);
fn render_pane(...);
fn pane_rect(...);
fn collect_interactive_regions(&self, viewport: Rect, out: &mut Vec<InteractiveRegion>);
fn handle_input(&mut self, event: InputEvent, target: Option<ElementId>);
```

Existing prototypes should remain accessible as explicit dev mode:

```text
http://localhost:8080/?prototype=page_sections_v1
cargo run -- --prototype page_sections_v1 snapshot full 140 60
```

But the root/default route should run `SiteApp`:

```text
http://localhost:8080/
cargo run -- snapshot full 140 60
```

If implementation cost is lower, the first pass may keep prototype snapshot commands unchanged and add site snapshot support only for `snapshot full`; but the preferred direction is for snapshot commands to work against whichever runtime is active.

## Input Router Refactor

The current `InputRouter` depends directly on `Prototype`:

```rust
pub fn handle_input(&self, prototype: &dyn Prototype, event: InputEvent)
```

Refactor this so the router can target the production runtime mutably. A good approach:

```rust
pub trait InputTarget {
    fn collect_interactive_regions(&self, viewport: Rect, out: &mut Vec<InteractiveRegion>);
    fn handle_input(&mut self, event: InputEvent, target: Option<ElementId>);
}
```

Then:

```rust
pub fn handle_input(&self, target: &mut dyn InputTarget, event: InputEvent)
```

Implement `InputTarget` for the new runtime enum. Old prototypes can remain behind the runtime enum and be called through their existing `&self` methods.

## Initial Site Behavior

The first production `SiteApp` should render the same broad structure as `page_sections_v1`, not new visual content:

- terminal shell using existing chrome
- fixed header
- fixed footer
- scrollable body
- six section placeholders:
  - hero landing
  - product demo
  - explanation
  - evals
  - call to action
  - more info

Use the same typed `ElementId` model for interactive regions. If new ids are needed, add enum variants rather than string ids.

## Inspector Direction

Do not overbuild the inspector immediately after compaction.

The next inspector focus should be spacing/size, not colors/content:

- nav chip `padding_x`
- nav chip `gap_after`
- header height
- footer height
- section content x margin
- section content y offset

Because the production app will use `&mut self`, these should be ordinary fields, not `Cell`s.

## Verification To Run

After implementing the first pass:

```sh
cargo fmt --all
cargo check
cargo check --target wasm32-unknown-unknown
cargo run -- snapshot full 140 60
cargo run -- --prototype page_sections_v1 snapshot full 140 60
```

If old prototype snapshots break, fix them before continuing. The point is to make the production site primary without losing the prototype loop.

## Known Warnings

Existing unrelated warnings remain in older prototypes:

- unused `instances_total` in `hero_human_model_correlated_v1.rs`
- unused `instances_total` in `hero_human_model_v1.rs`
- unused constants/fields/methods in `hero_llm_session_playback_v1.rs`

Do not spend time on these unless they block the build.

## Workflow Notes

- Keep this as a structure/runtime migration, not a redesign.
- Do not resurrect the failed broad hero concept batch.
- Keep prototypes available for experiments, but stop treating them as the production destination.
- Use `apply_patch` for manual edits.
- Use typed ids for internal routing. Avoid string ids except for user-facing CLI pane/prototype names.
- Keep hot input/render infrastructure allocation-conscious.
