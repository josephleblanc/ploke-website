# ratzilla

1. One-sentence takeaway: `ratzilla` is the clearest direct model here for a Rust/WASM terminal-themed website, because it proves you can render Ratatui-style interfaces in the browser with a clean developer workflow.
2. What it is: A Rust crate for building terminal-themed web apps with WebAssembly, `trunk`, and Ratatui primitives; it ships examples, templates, and a browser boot path that keeps the terminal mental model intact.
3. Why it matters for the Ploke site: It maps closely to the stack you want, and its example-driven approach is a good fit for a landing page that mixes product messaging with live terminal-like interaction.
4. Ideas worth borrowing: Use a wasm-first Rust app shell, keep layout and widget semantics close to terminal UI patterns, lean on a simple boot flow, and make the page feel like a living TUI rather than a generic marketing site.
5. Risks or constraints: The crate is an app framework/integration layer, not a design system; if we copy it too literally, the site may read as a demo instead of a polished startup homepage. It also depends on `trunk` and browser-side Rust conventions that may constrain deployment choices.
6. Recommendation for this prototype: Direct adoption for the runtime stack and interaction model, inspiration only for presentation. Use it as the baseline for browser-hosted Rust/TUI rendering, then layer in stronger branding, motion, and conversion-oriented sections separately.
