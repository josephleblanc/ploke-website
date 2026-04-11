# Research Synthesis

## Recommended baseline

The current strongest prototype direction is:

- `ratzilla` as the primary runtime experiment for a Rust/WASM terminal-native web surface.
- `opaline` as the visual-system reference for semantic tokens, restrained palette design, and high-signal gradients.
- `devsm` as the main information-architecture reference for graph, status, and log presentation.

This combination best matches the product and audience:

- It stays authentically Rust-first.
- It preserves a real terminal mental model.
- It supports a homepage centered on proof, structure, and measurable outcomes rather than generic startup copy.

## Strong secondary references

- `tui-skeleton` for loading and data-arrival states.
- `tui-tabs` for terminal-flavored navigation and section switching.
- `tui-splitflap` for one deliberate hero or proof-strip flourish.
- `iocraft` for component and interaction philosophy rather than direct adoption.

These are useful if we want the site to feel reactive and polished without overbuilding the first prototype.

## Inspiration only

- `extui` for the “screen as buffer” mindset and minimal primitive philosophy.
- `sandspiel` for the principle of immediate visual intrigue, but not for stack or interaction density.

These are better treated as aesthetic or conceptual references than implementation targets.

## Proposed prototype shape

The first terminal-centric prototype should likely include:

- A landing page hero built as a full-screen terminal pane rather than a static banner.
- An eval-results section visible immediately on first load, using terminal-styled charts or graph panels.
- Clear top-level paths for GitHub, blog, and commercial-license contact.
- One memorable motion moment, such as split-flap proof rotation or a graph traversal reveal.
- Calm loading states that look like terminal dashboards, not web spinners.

## Design guardrails

- Do not turn the homepage into a fake shell toy with commands that hide the actual message.
- Do not use more than one or two signature effects in the first viewport.
- Do not let visual density obscure the eval claims or the next-step actions.
- Do not confuse “terminal aesthetic” with monochrome flatness; the prototype still needs hierarchy and delight.

## Suggested next prototypes

1. `dashboard-hero`: a full-screen terminal-pane homepage with immediate eval graph, compact nav tabs, and restrained motion.
2. `hybrid-shell`: terminal hero and metrics surface on top, with a more readable article/blog layout below.
3. `proof-strip`: lighter overall shell, but with a strong animated proof banner and interactive code-graph teaser.

## Current recommendation

Build `dashboard-hero` first.

It is the best stress test for the product story because it forces us to answer the hard questions early:

- Can the site feel authentically terminal-native in the browser?
- Can we show eval proof immediately without clutter?
- Can we make a Rust developer think “this is built by people who actually live in these tools” within the first few seconds?
