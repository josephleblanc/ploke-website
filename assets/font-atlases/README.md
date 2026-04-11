# Font Atlases

Static `.atlas` files are generated design assets for the WebGL terminal backend.

The production site currently stays on crates.io `ratzilla = "0.3.0"`, which depends on `beamterm-data = "0.10.0"`. Generated atlas files must use the matching Beamterm atlas format, currently header bytes:

```text
ba b1 f0 a7 03
```

## Current Test Asset

`hack-18.atlas` was generated from the local Hack TTFs:

```text
web-projects/Hack/build/ttf/Hack-Regular.ttf
web-projects/Hack/build/ttf/Hack-Bold.ttf
web-projects/Hack/build/ttf/Hack-Italic.ttf
web-projects/Hack/build/ttf/Hack-BoldItalic.ttf
```

The compatible generator source was checked out from:

```text
https://github.com/junkdog/beamterm.git
tag: beamterm-v0.10.0
```

The local fontconfig file used for generation pointed only at the local Hack TTF directory:

```xml
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "fonts.dtd">
<fontconfig>
  <dir>/home/brasides/code/ploke-dev/web-projects/Hack/build/ttf</dir>
</fontconfig>
```

Generation command:

```sh
FONTCONFIG_FILE=/tmp/ploke-hack-fonts.conf \
  cargo run --manifest-path /tmp/beamterm-v0.10.0/beamterm-atlas/Cargo.toml \
  --bin beamterm-atlas -- Hack \
  --line-height 1.0 \
  --font-size 18.0 \
  --emoji-font Hack \
  --output assets/font-atlases/hack-18.atlas \
  --check-missing \
  --symbols-file /tmp/beamterm-v0.10.0/beamterm-data/atlas/additional-symbols.txt
```

Generation output summary:

```text
Font family: Hack
Font size: 18.270
Texture size: 13x672x163
Cell size: 13x21
Total glyph count: 4636
```

This first asset intentionally uses `--emoji-font Hack` because the current development environment does not have `Noto Color Emoji` installed. Revisit emoji coverage later if the visual language starts depending on emoji or Nerd Font glyphs.
