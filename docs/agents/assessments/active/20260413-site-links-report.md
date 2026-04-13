# Site Links Report

Status: `active`
Date: `2026-04-13`

## Bottom Line

Outbound links do not need a major HTML/WebGL/ratzilla rewrite. The current site already has three practical insertion surfaces:
- the header nav buttons in [src/site/components/header_nav.rs](/home/brasides/code/ploke-dev/src/site/components/header_nav.rs)
- the footer labels in [src/site/components/footer.rs](/home/brasides/code/ploke-dev/src/site/components/footer.rs)
- the dedicated `05 / call to action` section in [src/site/components/section.rs](/home/brasides/code/ploke-dev/src/site/components/section.rs)

The current runtime is terminal-surface based, not DOM-anchor based. `WebGl2BackendOptions::enable_hyperlinks()` is already enabled in [src/main.rs](/home/brasides/code/ploke-dev/src/main.rs), but there is no existing click-to-URL dispatch layer. That means outbound links should be treated as actions on existing interactive regions, not as a new HTML anchor tree.

## What Is Already Possible

1. Header nav buttons already have typed regions and labels.
   The GitHub, License, and Contact buttons are already separate interactive regions with stable ids. That makes them the cheapest place to attach outbound targets without changing layout or the router model.

2. Footer labels already read like links.
   The footer already renders `GitHub`, `Blog`, and `Contact` as underlined accent spans. Turning those labels into actual outbound targets would preserve the current composition and only add action wiring.

3. The CTA section already has a dedicated renderer.
   `05 / call to action` is already isolated from the generic section path and can be used as the main external routing block without restructuring the rest of the page.

## Practical Insertion Points

- `GitHub`: header nav button, footer label, or CTA route.
  Best fit for a direct repo URL or issue tracker URL.
- `Blog`: footer label or CTA route.
  This is not a stable browser-native control yet, so it should be wired as a plain outbound URL target on the existing text region.
- `Contact`: CTA route and footer label.
  This is the natural `mailto:` target.

The lowest-friction path is to attach a small outbound-target field to the existing button/route data and keep the render tree unchanged.

## What `mailto:` Means Here

`mailto:` should mean "open the user’s mail client with a prefilled destination address."

In this site, that should be wired as a URL target, not as a special form or backend endpoint:
- store a `mailto:someone@example.com` URL on the Contact route
- when the user clicks the Contact region, invoke the browser open/navigation path for that URL
- keep the visual copy as a plain link label so the UI still reads like a closing action

If the project does not yet have a public contact address, the target should be parameterized rather than hardcoded into layout code.

## Constraints

- The site uses ratzilla/WebGL surfaces, so the content is rendered into canvas-like terminal surfaces rather than DOM anchors.
- The multi-surface setup already routes input by `ElementId`, so links should stay region-based and action-driven.
- A major HTML restructure would buy little here; the better fit is a small outbound-action layer on top of the existing region model.
- Native link styling is already supported by the render backend, but browser click behavior still needs a URL-opening action path.

## Minimal Viable Implementation

1. Add a compact outbound target to the existing header/footer/CTA data.
2. Keep the current render layout and styling.
3. On click, map the selected region to a URL and open it from the wasm/browser layer.
4. Use `mailto:` for Contact and plain HTTPS URLs for GitHub and Blog.
5. Keep this out of the inspector/layout system unless you want to tune labels or placement later.

## Notes

- The repo already contains clear route labels for GitHub, Blog, and Contact, so the report does not recommend inventing a new navigation pattern.
- The current site shell is already close to supporting this as a small action extension, not a structural rewrite.
