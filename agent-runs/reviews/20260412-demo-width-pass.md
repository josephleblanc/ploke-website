# Demo Width Pass

Date: `2026-04-12`

## Scope

Establish a repeatable shell snapshot workflow for the production-site demo section that covers:

- wide desktop review
- tighter laptop review
- first-pass mobile portrait review

## Saved Snapshots

- `agent-runs/reviews/20260412-demo-width-pass/demo-pane.140x60.after.txt`
- `agent-runs/reviews/20260412-demo-width-pass/demo-pane.120x60.after.txt`
- `agent-runs/reviews/20260412-demo-width-pass/demo-pane.80x80.after-v2.txt`
- `agent-runs/reviews/20260412-demo-width-pass/demo-pane.step11.140x60.after-v2.txt`
- `agent-runs/reviews/20260412-demo-width-pass/demo-pane.step11.80x80.after-v3.txt`
- `agent-runs/reviews/20260412-demo-width-pass/body-surface.120x52.txt`
- `agent-runs/reviews/20260412-demo-width-pass/body-surface.72x84.txt`

## Working Width Matrix

- Desktop pane review: `cargo run -- snapshot pane 140 60 demo`
- Tight laptop pane review: `cargo run -- snapshot pane 120 60 demo`
- Mobile portrait pane review: `cargo run -- snapshot pane 80 80 demo`
- Desktop body review: `cargo run -- snapshot surface body 120 52`
- Mobile body review: `cargo run -- snapshot surface body 72 84`

These are review buckets, not exact browser/device emulation. The current goal is stable comparison across passes, especially for terminal-native sections that need to survive narrower widths before we do more detailed browser/device tuning.

## Findings

1. The previous demo layout failed the narrow check.
   - At `80x80`, the playback pane effectively disappeared and only the callout column remained.

2. The current demo layout now has a usable narrow fallback.
   - Wide/tight desktop still use side-by-side playback plus callouts.
   - Narrow/mobile switches to a stacked layout: playback first, then callouts, with no connector lane.

3. The playback rail is cleaner after tool-result normalization.
   - `read_file` completion rows now summarize to repo-relative paths instead of leaking long host-specific paths.

## Remaining Risks

- The `80x80` mobile bucket is readable, but still dense once the replay reaches later steps.
- The mobile body snapshot currently only validates the hero by default; section-specific mobile review should continue using pane snapshots until section-scrolling snapshots become part of the review loop.
- Browser/device checks still matter later because the multi-surface runtime and font atlas are not fully represented by shell snapshots alone.
