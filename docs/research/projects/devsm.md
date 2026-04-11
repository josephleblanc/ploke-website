# devsm

1. One-sentence takeaway: `devsm` is a config-driven development service manager that turns a workspace into an orchestrated graph of actions, logs, tests, and statuses.

2. What it is: The tool manages services and commands through `devsm.toml`, supports dependencies between actions, streams aggregated logs, handles profiles and cache keys, and exposes a CLI/TUI split backed by an RPC daemon.

3. Why it matters for the Ploke site: This is the strongest inspiration for the product story because Ploke also wants to surface structure, relationships, and measurable outcomes. The config-driven graph model maps well to an eval-results dashboard and to explaining how Ploke understands a codebase.

4. Ideas worth borrowing: Show a visible task graph, present live status and logs in a compact terminal dashboard, surface filtering and workspace context, and use the config-driven orchestration idea as a way to make the site feel operational rather than decorative.

5. Risks or constraints: It is much more operational than promotional, so a literal translation would bury the marketing message under CLI density. The tmux/daemon/service-manager framing is powerful but not the main product, so it should not dominate the homepage.

6. Recommendation for this prototype: Inspiration only, with selective reuse. Borrow the graph/status/log presentation model and the strong config-driven structure, but keep the website focused on eval proof, product positioning, and conversion paths.
