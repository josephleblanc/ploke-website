# Handoff: Inspector Spacing Trait Next

Date: `2026-04-11`

## Current Objective

Continue production-site inspector work. The next specific design task is to define a general spacing-related inspector abstraction, likely named something like `InspectSpacing`.

The user wants to think through the set of spacing/size properties that should be exposed across components before implementing the full trait.

## Runtime State

`SiteApp` is the default runtime.

Open production site:

```sh
trunk serve
```

Then:

```text
http://localhost:8080/
```

Prototype index remains explicit:

```text
http://localhost:8080/?index=1
```

Old prototypes remain explicit:

```text
http://localhost:8080/?prototype=page_sections_v1
http://localhost:8080/?prototype=bar_chart_studies_v1
```

## Current Inspector Behavior

Implemented in:

- `src/site/app.rs`
- `src/site/components/header_nav.rs`
- `src/site/shell.rs`
- `src/main.rs`

Clickable inspectable elements in production site:

- header nav buttons: Product, Demo, Evals, GitHub, License, Contact
- header chrome
- footer chrome

Current editable properties:

- header nav button `padding_x`
- header nav button `gap_after`
- header `height`
- footer `height`

Current controls:

- `]` or down arrow: next property
- `[` or up arrow: previous property
- `+`, `=`, right arrow: increase selected property
- `-`, left arrow: decrease selected property
- `r`: reset selected property
- `esc`: close inspector

Important: `tab` was deliberately removed from inspector property selection because it conflicts with browser focus behavior and feels jarring.

## Recent Fixes

Added CLI inspector snapshots for the production site:

```sh
cargo run -- snapshot inspect <width> <height> <target> [property-index]
```

Examples:

```sh
cargo run -- snapshot inspect 140 60 product
cargo run -- snapshot inspect 140 60 product 1
cargo run -- snapshot inspect 140 60 header
```

Allowed targets:

- `header`
- `footer`
- `product` or `nav.product`
- `demo` or `nav.demo`
- `evals` or `nav.evals`
- `github` or `nav.github`
- `license` or `nav.license`
- `contact` or `nav.contact`

Added `Clear` before rendering the inspector panel in `SiteApp::render_inspector`. This appears to prevent underlying border/content bleed-through. The snapshot showed the horizontal header rule stopping cleanly at the inspector border.

`AGENTS.md` was updated to include:

```sh
cargo run -- snapshot inspect <width> <height> <target> [property-index]
```

## Typed Id / Graph Direction

The user wants parser-inspired type safety, but explicitly does **not** want global edge tables.

Keep this rule:

- Types constrain valid relationships.
- Relation values live locally in the components that use them.
- Do not add `SITE_EDGES`, `UiEdge`, or a global relationship registry.

Relevant file:

- `src/site/graph.rs`

Existing useful typed relation:

```rust
Controls<HeaderButtonId, SectionId>
```

Used locally in:

- `src/site/components/header_nav.rs`

## Likely Next Design Direction

Start designing a reusable spacing inspector API. Do this before broad implementation.

Possible shape to discuss/implement:

```rust
trait InspectSpacing {
    fn spacing_property_count(&self) -> usize;
    fn spacing_property(&self, index: usize) -> Option<SpacingPropertyView<'_>>;
    fn adjust_spacing_property(&mut self, index: usize, delta: SpacingDelta);
    fn reset_spacing_property(&mut self, index: usize);
}
```

Potential property model:

```rust
struct SpacingPropertyView<'a> {
    label: &'static str,
    value: u16,
    min: u16,
    max: u16,
    default: u16,
    unit: SpacingUnit,
    help: Option<&'a str>,
}
```

Potential units/categories:

- cells
- rows
- columns
- boolean-ish toggles for separator visibility

Immediate candidate properties:

- nav chip `padding_x`
- nav chip `gap_after`
- header `height`
- footer `height`
- section x margin
- section top offset / vertical centering
- section content max height
- section separator vertical offset
- section separator visibility

Architectural preference:

- Avoid a giant central `match`.
- Prefer component-local implementations.
- Use borrowed/static labels and stack values where possible.
- Avoid per-event heap allocation in input/inspector code.
- Use normal `&mut self` in production components.
- Avoid `Cell`/`RefCell` inside production components unless there is a specific reason.

## Files To Inspect Next

Start with:

- `src/site/app.rs`
- `src/site/components/header_nav.rs`
- `src/site/shell.rs`
- `src/site/components/section.rs`
- `src/site/pages/home.rs`

The section renderer is currently mostly stateless:

- `render_section(...)`
- fixed horizontal margin of `6`
- vertical centering with `top_margin = area.height.saturating_sub(12) / 2`
- fixed content max height `12`
- separator near bottom at `area.height.saturating_sub(2)`

To make section spacing inspectable, the current stateless section rendering probably needs a small layout/config struct owned by `HomePage`.

## Verification Status

Recently passed:

```sh
cargo fmt --all
cargo check
cargo check --target wasm32-unknown-unknown
cargo test
cargo run -- snapshot inspect 140 60 product
cargo run -- snapshot inspect 140 60 header
```

Known warnings remain from older prototypes and snapshot helpers. They are not blocking.

## Workflow Rules

- Use `apply_patch` for manual edits.
- Use shell snapshots to verify visual behavior.
- When reviewing UI snapshots, capture output with `tee` into a relevant run/review directory and cite the saved file path.
- Keep the production path focused; do not restart broad hero prototype generation.
- The user is sensitive to overbuilt/global abstractions. Keep abstractions local, type-safe, and useful.
