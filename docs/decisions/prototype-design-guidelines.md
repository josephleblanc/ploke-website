# Prototype Design Guidelines

## Goal

Build a Rust-first website prototype for Ploke that feels terminal-native, stays lightweight to host, and keeps as much presentation and interaction work on the visitor's machine as is practical.

This specific prototype track is intentionally extreme:

- push as far as practical toward an all-Rust, all-WASM site
- keep the whole experience inside a terminal-native visual language
- treat even blog, navigation, and supporting pages as part of the same terminal-native pane system

Other prototype tracks can explore more mixed or conventional web patterns later. This one should not.

## Core principle

Prefer a static or near-static hosting model.

That means:

- the server should mostly serve files
- the browser should handle rendering, animation, and interaction
- public data shown on the site should preferably be prepared ahead of time and shipped as static assets or small versioned JSON files

## Web execution model

For this prototype, it helps to separate three things:

### 1. Build time

This happens before deployment.

Examples:

- compile Rust into WebAssembly
- bundle static assets
- transform eval artifacts into compact website-facing JSON
- choose which public metrics JSON should be published
- package blog and supporting content for the wasm app to render

This is where we should do as much heavy lifting as possible.

### 2. Server time

This happens on the machine hosting the website.

For the initial prototype, the server should do very little:

- return HTML, CSS, JS glue, `.wasm`, images, fonts, and data files
- optionally serve small versioned JSON files that the client can fetch at runtime
- optionally handle simple contact-form forwarding later if needed

Avoid depending on a server-rendered app for the prototype unless we find a clear reason we need it.

### 3. Client time

This happens in the visitor's browser on their machine.

Examples:

- loading the page
- downloading and instantiating the WebAssembly app
- rendering the interface
- animating terminal effects
- switching tabs or views
- fetching small public JSON data files
- filtering or inspecting preloaded eval data

This is where the terminal-like interaction should live.

## What WebAssembly means here

In this setup, Rust code is compiled into a `.wasm` file and downloaded by the browser. The browser executes that code on the client's machine inside a sandboxed runtime.

In practice:

- the hosted site serves the `.wasm` file
- the browser downloads it like any other asset
- JavaScript glue or a framework bootstraps it
- the WebAssembly code runs locally in the page

For this prototype, the preferred model is:

- keep the wasm app stable
- let it fetch small public JSON files for things like hero metrics
- update those JSON files without needing to recompile the wasm binary every time metrics change

So if we build the site this way, most of the UI logic is not running on our server after the files are served. It runs on the user's machine.

## Terminology check

Your terminology is close enough.

Useful phrasing:

- "server" or "host" for the machine serving the website files
- "client" for the visitor's browser
- "client-side rendering" when the browser builds the interactive UI
- "static hosting" when the server mainly serves files and does not compute each page on demand

## Practical constraints

Running on the client does not mean zero cost.

Costs still exist in:

- download size
- startup latency while `.wasm` downloads and instantiates
- browser memory and CPU usage
- mobile-device performance

So "client-side" is not automatically "lightweight." It mostly means we are shifting work away from the server and onto the browser.

More precise performance stance:

- modern browsers are designed to make wasm startup practical, especially with streaming instantiation and caching
- small or moderate wasm applications are not automatically a problem
- performance risk grows with code size, asset size, and unnecessary runtime work
- we should judge this prototype by measurement on real devices, not by generic fear about wasm

## Prototype rules

### 1. Prefer static hosting

Assume the first deploy target can be a simple static host.

That implies:

- ship the site as files
- publish small JSON data files alongside the app
- ship content as static assets where possible
- avoid a required backend for normal browsing

### 2. Precompute data

Do not read directly from live eval directories in production.

Instead:

- snapshot chosen eval artifacts into this repo
- derive a compact JSON view for the hero and supporting panels
- treat that derived JSON as a versioned public input to the site
- allow the wasm app to fetch that JSON at runtime so metrics can change without recompiling the app

### 3. Keep the runtime small

For this prototype, Rust/WASM is the default surface for the whole site:

- terminal-like rendering
- interactive graph or dashboard behavior
- animated transitions with real state
- blog and long-form reading views rendered inside the same shell
- navigation, tabs, and content transitions rendered in the same shell

The discipline here is not "only use wasm where strictly necessary." The discipline is:

- keep the wasm app well-engineered
- keep the terminal language consistent across the whole site
- avoid unnecessary complexity inside that all-in constraint

### 4. Progressive loading

The user should see something useful before all effects are ready.

Preferred behavior:

- initial shell and key message render fast
- hero metrics appear quickly, whether embedded in the page or fetched as a small JSON file
- distinctive effects should enhance the first screen, not block it

### 5. Separate proof from spectacle

Visual effects should support understanding, not delay it.

The homepage should reveal, in order:

1. what Ploke is
2. why the eval results matter
3. what the visitor should do next

### 6. Design for graceful fallback

If an effect is delayed or unavailable because of normal web conditions:

- core copy should still read clearly
- key numbers should still be visible
- navigation should still work

Examples of normal conditions:

- cold-cache first visit
- slow network
- browser differences
- low-powered or thermally constrained devices
- reduced-motion preferences

This is not a license for poor engineering. If performance problems come from our own code, that is a defect. The fallback rule exists because robust software still has to survive conditions outside our control.

### 7. Minimize required server features

For the prototype, only add server-side behavior when truly necessary.

Likely acceptable later:

- contact form endpoint
- simple analytics proxy if we choose one

Not preferred for the first pass:

- server-side session state
- runtime database dependency
- live per-request page rendering

## Recommended architecture for this prototype

### Good first target

- static `index.html`
- Rust/WASM app for the interactive shell
- small versioned JSON files for eval data
- blog and supporting content rendered by the same Rust/WASM shell

### Good split of responsibilities

Build step:

- compile wasm
- transform eval data
- choose and publish public JSON snapshots
- package assets

Server:

- serve files

Client:

- render terminal UI
- animate graphs and transitions
- fetch small public JSON files
- switch views
- inspect already-loaded data

## Design implications

Because we want low server load, the prototype should bias toward:

- snapshot-based hero metrics exposed as small static JSON files
- browser-side filtering and interaction
- browser-rendered content views inside the same terminal-native pane system
- limited, deliberate animation
- a small number of polished interactive areas rather than a fully dynamic site

## Anti-goals

Avoid these in the first prototype:

- a backend-heavy architecture without a clear need
- fetching large raw eval artifacts directly in the browser
- requiring the server to compute charts on request
- treating generic wasm fear as a substitute for actual profiling
- shipping avoidably large assets or code paths before we measure whether they are justified

## Open questions

- Whether `ratzilla` gives us the right startup and rendering tradeoffs once measured on a mid-tier phone
- Whether the hero metrics should be embedded in HTML or loaded from a small JSON file
- How content-heavy pages like blog posts and licensing information should be represented inside the same terminal-native pane system without becoming tedious to read

## Performance posture

For this prototype, the correct standard is:

- write the Rust/WASM app well
- use browser-friendly loading paths
- keep payloads disciplined
- measure startup and frame pacing on real devices

We should assume a terminal-style UI is a realistic target for smooth rendering on modern hardware, but we should verify that assumption with profiling rather than treat it as guaranteed.

## Prototype workflow

The implementation workflow for this crate is:

- keep prototype concepts easy to copy and mutate
- keep render and snapshot contracts stable
- use shell snapshots as the default inspection loop during iteration

The detailed rules for that workflow live in [`prototype-workflow.md`](/home/brasides/code/ploke-dev/docs/decisions/prototype-workflow.md).
