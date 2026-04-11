# extui

1. One-sentence takeaway: `extui` is a deliberately minimal, low-level Unix TUI crate that shows how far a sharp terminal aesthetic can be pushed with compact rendering primitives.

2. What it is: It centers on `Rect`-based layout, double-buffered rendering, custom VT escape generation, and lightweight event handling. The crate explicitly chooses constraints like 8-bit color, fixed-size cell storage, and Unix-only support to keep the core small and fast.

3. Why it matters for the Ploke site: The value here is not a web stack, but a design language for terminal-first interfaces. The buffer, cell, and layout model are a good mental template for building a website that feels like a real terminal app instead of a generic marketing page.

4. Ideas worth borrowing: Use a grid/rect mental model for layout, keep rendering primitives small and composable, treat the page like a buffered terminal screen, and expose a few carefully chosen interactive states instead of a broad UI toolkit.

5. Risks or constraints: This is intentionally narrow and Unix-specific, so it is not a direct fit for the website runtime. Its aesthetic leans utility-first and may feel too austere if copied literally.

6. Recommendation for this prototype: Inspiration only. Borrow the minimal primitive philosophy and the “screen as buffer” framing, but do not copy the crate’s platform assumptions or low-level implementation style into the site itself.
