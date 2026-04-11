# tui-tabs

One-sentence takeaway: a useful interaction pattern for terminal-style navigation without falling back to a generic web tab bar.

What it is: a Ratatui tab navigation widget that renders individually bordered tabs with rounded corners, a continuous baseline, optional indicators, and a compact builder API. The active tab visually opens into the content below.

Why it matters for the Ploke site: the site needs clear wayfinding for product, blog, GitHub, and contact paths. This pattern gives us a terminal-native navigation model that can still feel polished and readable in the browser.

Ideas worth borrowing: use boxed tabs to create strong page sections or sub-navigation; make the active state visually "cut into" the content area; keep the layout terse and highly legible so the interface feels like a tool, not a brochure.

Risks or constraints: tab chrome can consume vertical space quickly, which is expensive on mobile and may crowd the main message. If used too broadly, it can make the site feel like an app shell instead of a focused landing page.

Recommendation for this prototype: direct inspiration for top-level navigation and possibly a blog/category switcher, but keep it sparse and only use it where the tab metaphor genuinely helps orientation.
