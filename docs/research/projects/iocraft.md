# iocraft

## One-sentence takeaway
`iocraft` is the clearest inspiration here for a terminal-style site that feels like a real app, not a static brochure, because it frames text UI as declarative, reactive, and polished.

## What it is
`iocraft` is a Rust library for building CLIs, TUIs, and text-based interfaces with a React-like component model, flexbox layout, hooks, and interactive/animated elements.

## Why it matters for the Ploke site
Its pitch maps well to a Rust/WASM marketing site that needs structure, motion, and state without abandoning the terminal aesthetic. The component model could make the landing page, eval graph, nav, and content sections feel like one coherent app.

## Ideas worth borrowing
- Use a declarative component tree for the site shell instead of imperative page assembly.
- Treat interactive panels, counters, and live metrics as first-class components.
- Use a hook-driven state model for timed reveals, animations, and route transitions.
- Keep layout text-centric and compact, with terminal framing and minimal chrome.

## Risks or constraints
- The API is aimed at terminal apps, so the exact component/runtime model may not translate cleanly to browser UI.
- A React-like abstraction can become heavy if we only need a small landing site.
- If the site needs deep browser integration, routing, or custom canvas/WebGL effects, `iocraft` is more conceptual than directly reusable.

## Recommendation for this prototype
Borrow the interaction model and composition style, not the crate itself. Use it as a design reference for how the site should feel: declarative, reactive, and animated, while implementing the web version in a WASM-friendly browser stack.
