# Handoff: Production Site Runtime + Typed UI Graph

Date: `2026-04-11`

## Current Objective

Continue building the production-directed Ploke website runtime and dev inspector.

The user shifted away from disposable hero prototypes and wants the production path to become primary. The current default website is intentionally still a placeholder structure:

- terminal-style shell
- fixed header
- scrollable page sections
- fixed footer
- inspector/debug tooling for layout/spacing work

Do not start a new visual redesign immediately. The likely next step is to make the inspector more useful for spacing/size controls on production components.

## Active Runtime Direction

Option C has been implemented:

```text
SiteApp is the default runtime.
Old prototypes are explicit dev/experiment mode.
```

Default production site:

```sh
trunk serve
```

Open:

```text
http://localhost:8080/
```

Explicit prototype mode still works:

```text
http://localhost:8080/?prototype=page_sections_v1
http://localhost:8080/?prototype=bar_chart_studies_v1
```

Snapshot examples:

```sh
cargo run -- snapshot full 140 60
cargo run -- --prototype page_sections_v1 snapshot full 140 60
```

## Important Recent Fix

The static `index.html` prototype index was floating over the production site at `/`.

That has been fixed:

- `/` now shows the production `SiteApp`
- `/?index=1` shows the prototype index
- `?prototype=...` still opens prototypes directly

File:

- `index.html`

## Key Files

Production site:

- `src/site/mod.rs`
- `src/site/app.rs`
- `src/site/shell.rs`
- `src/site/route.rs`
- `src/site/data.rs`
- `src/site/pages/home.rs`
- `src/site/components/header_nav.rs`
- `src/site/components/footer.rs`
- `src/site/components/section.rs`

Typed UI graph:

- `src/site/graph.rs`

Shared input/runtime:

- `src/main.rs`
- `src/ui/input.rs`
- `src/ui/contracts.rs`
- `src/ui/snapshot.rs`

Existing prototype compatibility changes:

- `src/ui/prototypes/page_sections_v1.rs`
- `src/ui/prototypes/bar_chart_studies_v1.rs`
- `src/ui/prototypes/hero_llm_session_playback_v1.rs`

## Typed UI Graph Direction

The user explicitly wanted the parser-inspired approach:

```text
the types dictate which relationships can and cannot exist;
the compiler rejects invalid relationships.
```

This is modeled in `src/site/graph.rs` with:

- typed ids: `SiteId`, `ShellId`, `HeaderId`, `BodyId`, `FooterId`, `HeaderButtonId`, `SectionId`
- compact static ids using `NodeKey::static_hash(...)`
- marker traits: `UiNode`, `ContainerNode`, `ControlNode`, `ControlTargetNode`, `InspectableNode`
- relationship capability traits: `CanContain<T>`, `CanControl<T>`
- constrained relation structs: `Contains<S, T>`, `Controls<S, T>`

Current important relation:

```rust
impl CanControl<SectionId> for HeaderButtonId {}
```

So this is valid:

```rust
Controls::new(graph::NAV_DEMO, SECTION_DEMO)
```

But invalid source/target combinations should fail to compile unless explicitly allowed.

## Important Correction

Do **not** add a global edge table.

An attempted `UiEdge` / `SITE_EDGES` registry was added and then removed because it was the wrong abstraction. It was a gross global second source of truth and not what the user wanted.

The correct rule:

- Keep typed ids.
- Keep constrained relation structs.
- Store relation values locally where components actually use them.
- Do not create a global relationship registry unless there is a real runtime graph-query need.

Current local example:

In `src/site/components/header_nav.rs`, `HeaderButton` owns:

```rust
id: HeaderButtonId,
controls: Option<Controls<HeaderButtonId, SectionId>>,
```

Examples:

```rust
Controls::new(graph::NAV_DEMO, SECTION_DEMO)
Controls::new(graph::NAV_EVALS, SECTION_EVALS)
Controls::new(graph::NAV_CONTACT, SECTION_CTA)
```

`GitHub` currently has `controls: None`; model external links separately later rather than pretending it controls a section.

## Input Id State

`ElementId` is now an alias for erased graph ids:

```rust
pub type ElementId = UiNodeId;
```

Compatibility constants exist in `src/ui/input.rs`:

```rust
ElementId::BODY
ElementId::HEADER
ElementId::FOOTER
ElementId::NAV_PRODUCT
ElementId::NAV_DEMO
ElementId::NAV_EVALS
ElementId::NAV_GITHUB
ElementId::NAV_LICENSE
ElementId::NAV_CONTACT
ElementId::study_card(index)
```

Use uppercase constants. Do not return to string ids.

## Inspector Current Behavior

The production `SiteApp` has a simple inspector:

- click a header nav button to select it
- inspector appears in upper right
- `+`, `=`, right arrow increase nav button `padding_x`
- `-`, left arrow decrease `padding_x`
- `r` resets `padding_x`
- `esc` closes

The inspector now displays:

- typed id path
- element label
- controlled section path, if any
- current `padding_x`

The inspector is still narrow. It only edits header button padding.

## Likely Next Step

Extend inspector/property editing for production components, focusing on spacing and size.

Good first targets:

- nav chip `padding_x`
- nav chip `gap_after`
- header height
- footer height
- section x margin
- section y offset
- section separator visibility / offset

Architectural preference:

- Use component-local typed ids and relationships.
- Use normal `&mut self` state inside production components.
- Avoid `Cell`/`RefCell` inside production components unless there is a clear reason.
- A boundary `Rc<RefCell<Runtime>>` in `main.rs` is acceptable for browser callbacks.
- Avoid central giant `match` routing tables where possible.
- Avoid global graph registries.

If adding traversal, prefer generics/traits/supertraits that make invalid paths unrepresentable. Do not implement traversal by building a global edge table.

## Verification Status

Recently passed:

```sh
cargo fmt --all
cargo check
cargo check --target wasm32-unknown-unknown
cargo test
cargo run -- snapshot full 140 60
cargo run -- --prototype page_sections_v1 snapshot full 140 60
```

Known warnings remain from older prototypes and old snapshot helper functions. They are not currently blocking.

## Workflow Notes

- Use `apply_patch` for manual edits.
- Use shell snapshots when reviewing UI.
- When asked to review UI snapshots, capture with `tee` into a run/review directory and cite the saved path.
- Keep shared infrastructure performance-aware: static typed ids, borrowed data, stack values, no per-event heap churn unless justified.
- The user is sensitive to overbuilt/global abstractions. Keep type-safety local and purposeful.
