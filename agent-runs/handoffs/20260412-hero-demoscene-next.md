# Handoff: Hero Landing Banner Options, Demoscene Next

Date: `2026-04-12`

## Current Objective

Continue the production-site hero landing from the multi-surface runtime.

The user likes the current direction overall: a real production hero inside the terminal-native page,
with inspector-controlled layout and variant exploration. The next direction is to add restrained
demoscene/text-mode art treatments, likely as reveal mechanics or right-side hero treatments rather
than more banner typography only.

## Immediate Next Step

Fix the inspector reveal issue first, then add demoscene-inspired options.

User-reported bug:

```text
when I change the reveal in the inspector nothing happens
```

Likely cause to inspect:

- The browser render loop passes elapsed time correctly.
- Snapshot animations prove reveal modes work when initialized by preset.
- Inspector changes probably do update `HeroLanding.spacing.size.height`, but if the current elapsed
  time is already well past the reveal duration, switching from `reveal=0` to `reveal=1/2/3` appears
  instantly complete.

Recommended fix:

- Track a local `reveal_started_at` or `reveal_generation` in `HeroLanding` / `HomePage`.
- When the reveal inspector field changes, restart reveal timing for the hero.
- Avoid using global browser time directly for reveal progress after interactive edits.
- Keep snapshot animation behavior deterministic.

After that, add demoscene options:

- `reveal = plasma`
- `reveal = raster-wipe`
- `right = wireframe-graph`
- `right = starfield`
- `right = scroller`

Best fit for Ploke: wireframe graph plus raster/plasma reveal, because it connects the style back to
code graph structure rather than becoming generic retro decoration.

## Current Hero State

Production site path, not old prototype path.

Important browser URLs:

```text
http://127.0.0.1:8080/?multi_surface=1
http://127.0.0.1:8080/?multi_surface=1&hero=unicode-block
http://127.0.0.1:8080/?multi_surface=1&hero=figlet
http://127.0.0.1:8080/?multi_surface=1&hero=minimal-ascii
http://127.0.0.1:8080/?multi_surface=1&hero=box-drawing
http://127.0.0.1:8080/?multi_surface=1&hero=shaded
http://127.0.0.1:8080/?multi_surface=1&hero=braille
```

The Trunk server was running at handoff:

```text
http://127.0.0.1:8080/
```

If it is not running:

```sh
env -u NO_COLOR trunk serve --address 127.0.0.1 --port 8080
```

## Active Files

Main implementation:

```text
src/site/components/hero_landing.rs
src/site/components/hero_banners.rs
src/site/pages/home.rs
src/site/app.rs
src/main.rs
src/ui/input.rs
src/site/components/mod.rs
```

Snapshot/review artifacts:

```text
agent-runs/hero-landing-options/20260412-snapshots/
```

Current uncommitted work includes:

```text
M src/main.rs
M src/site/app.rs
M src/site/components/mod.rs
M src/site/pages/home.rs
M src/ui/input.rs
?? agent-runs/hero-landing-options/
?? src/site/components/hero_banners.rs
?? src/site/components/hero_landing.rs
```

Do not revert unrelated changes.

## Banner Catalog

Banner definitions are now separated into:

```text
src/site/components/hero_banners.rs
```

Current `banner` inspector values:

```text
0  Unicode block wordmark
1  FIGlet-style ASCII
2  Minimal ASCII block letters
3  Box-drawing wordmark
4  Shaded ANSI/block wordmark
5  Braille/dot-density wordmark
```

The user specifically wanted the Unicode block wordmark restored as the default:

```text
█████╗  ██╗      ██████╗  ██╗  ██╗ ███████╗
██╔══██╗ ██║     ██╔═══██╗ ██║ ██╔╝ ██╔════╝
█████╔╝  ██║     ██║   ██║ █████╔╝  █████╗
██╔══╝   ██║     ██║   ██║ ██╔═██╗  ██╔══╝
██║      ███████╗╚██████╔╝ ██║  ██╗ ███████╗
╚═╝      ╚══════╝ ╚═════╝  ╚═╝  ╚═╝ ╚══════╝
```

## Hero Inspector Fields

The hero section can be selected by clicking the hero/body area while the hero is active.

Snapshot inspector command:

```sh
cargo run -- snapshot inspect 140 60 hero
```

Fields:

```text
align_x   0 left, 1 center, 2 right
align_y   0 top, 1 middle, 2 bottom
offset_x
offset_y
banner    0..5
reveal    0 none, 1 noise, 2 ripple, 3 faster noise
copy      0..3
right     0 terminal mock, 1 proof rail, 2 eval stats, 3 open slot
split
```

Controls:

```text
] / down      next property
[ / up        previous property
+ / = / right increase selected property
- / left      decrease selected property
r             reset selected property
PgUp/PgDn     move inspector panel
esc           close inspector
```

## Saved Snapshots

Review files:

```text
agent-runs/hero-landing-options/20260412-snapshots/banner-0-unicode-block.txt
agent-runs/hero-landing-options/20260412-snapshots/banner-1-figlet-ascii.txt
agent-runs/hero-landing-options/20260412-snapshots/banner-2-minimal-ascii.txt
agent-runs/hero-landing-options/20260412-snapshots/banner-3-box-drawing.txt
agent-runs/hero-landing-options/20260412-snapshots/banner-4-shaded-ansi.txt
agent-runs/hero-landing-options/20260412-snapshots/banner-5-braille-dot.txt
agent-runs/hero-landing-options/20260412-snapshots/banner-inspector-expanded.txt
agent-runs/hero-landing-options/20260412-snapshots/hero-ripple-terminal.anim.140x60.txt
agent-runs/hero-landing-options/20260412-snapshots/hero-block-noise.anim.140x60.txt
```

Use `tee` into this or a new run directory for further UI snapshot review.

## Verification Status

Passed after banner split and expanded catalog:

```sh
cargo check
cargo check --target wasm32-unknown-unknown
cargo test
env -u NO_COLOR trunk build
```

Latest tests: 11 passed.

## Workflow Rules

- Continue from the production site and `?multi_surface=1`, not the old hero prototype batch.
- Use `apply_patch` for manual edits.
- Keep demoscene effects restrained and product-relevant.
- Avoid decorative fake dashboards or random ASCII panels.
- Prefer demoscene effects that map to Ploke concepts: graph structure, symbol trace, retrieval,
  source evidence, terminal-native collaboration.
- Use shell snapshots for layout and animation proof.
- Use browser checks for multi-surface/font-atlas visual judgment.
- When reviewing UI snapshots, save them with `tee` and cite file paths.
