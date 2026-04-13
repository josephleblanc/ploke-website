# Hero Demoscene Options

Date: `2026-04-12`

## Saved Examples

- `hero-inspector-reveal-expanded.txt` shows the expanded inspector ranges: `reveal 0..5`, `right 0..6`.
- `plasma-wire.hero.anim.140x60.txt` shows `--hero plasma`: plasma text reveal plus wireframe graph right rail.
- `raster-wipe.hero.anim.140x60.txt` shows `--hero raster-wipe`: shaded banner with raster wipe plus wireframe graph.
- `starfield.hero.anim.140x60.txt` shows `--hero starfield`: minimal ASCII reveal plus starfield trace right rail.
- `scroller.hero.anim.140x60.txt` shows `--hero scroller`: box-drawing raster reveal plus moving route scroller.

## Readout

`raster-wipe` is the strongest main reveal direction. It keeps each sampled frame intentional, resolves by `1500ms`, and feels terminal-native without turning the whole hero into decorative noise.

`plasma-wire` is visually distinctive, but the last letters remain unresolved at `1500ms`; it should be tightened or used as a shorter prepass behind readable text.

`starfield` is better as a right-side treatment than a primary concept. It suggests retrieval space and symbol traces, but it risks generic retro decoration unless tied to code graph language.

`scroller` is useful as a narrow footer/right-rail motion accent. It should not carry primary product meaning because sparse frame captures make the shifting row feel less stable than the graph or raster treatments.

Recommended next combination: default Unicode or shaded banner, `raster-wipe` reveal, and `wireframe graph` right rail.
