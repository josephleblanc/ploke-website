# sandspiel

1. One-sentence takeaway: `sandspiel` is not a direct fit for the Ploke site, but it is a strong reference for using a small, playful simulation to create immediate visual intrigue.
2. What it is: A Rust/WASM plus WebGL falling-sand project with a heavy JavaScript shell, built around interactive cellular automata, sharing, and emergent visual behavior.
3. Why it matters for the Ploke site: It shows how an opening interaction can capture attention before the user reads, which is useful if we want eval stats or graph data to feel alive instead of static.
4. Ideas worth borrowing: Use an ambient, reactive background or micro-simulation; let data changes produce visible motion; make the first few seconds of the experience feel surprising without requiring instruction.
5. Risks or constraints: It is visually and architecturally much heavier than the site probably needs, and the JS/WebGL-centric stack is a poor match for a terminal-first Rust prototype. The interactivity can easily overwhelm the core message.
6. Recommendation for this prototype: Inspiration only. Borrow the attention-capture principle and maybe a lightweight data-driven animation, but avoid adopting the stack or the interaction density unless we decide the homepage needs a more experimental, game-like opening.
