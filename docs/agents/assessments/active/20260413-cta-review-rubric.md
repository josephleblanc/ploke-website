# CTA Review Rubric

Status: `active`
Date: `2026-04-13`

## Purpose

Use this rubric to critique CTA iterations for the Ploke site before the next creator pass.

## What To Look For

- Layout should feel like an exit, not three equal cards.
- Copy should sound like a Rust developer wrote it, not a landing-page generator.
- The section should close the story fast: one dominant action, two quieter alternatives.
- Commercial/licensing language should be clear without sounding like corpo fluff.
- Terminal-native style should stay compact and deliberate, not boxy and spacious.

## Common Failure Modes

- Three equal columns with too much empty space.
- Paragraph copy where short routes or commands would work better.
- Phrases that hedge, over-explain, or sound safety-optimized.
- “Learn more” energy where the user really needs a next move.
- Buyer/licensing copy that is vague, overpromising, or too enterprise-branded.

## Critique Questions

For each concept, ask:

1. Would a skeptical Rust developer believe this section came from the same product?
2. Does the hierarchy make the next step obvious in under two seconds?
3. Is the commercial path clear without dominating the whole section?
4. Does the composition feel intentional in a terminal frame, or just widened out?
5. Would I keep reading, or would I pick one link and leave?

## Review Standard

Prefer blunt feedback over polish talk. If a concept reads like a brochure, say so. If it feels like a real terminal-native close, say why.

## Round 1 Readout

- Best family: `launcher` in the `dev-ui` snapshot. It has the clearest terminal-native shape because the `$ github / $ blog / $ contact` pattern reads like a prompt menu instead of a brochure.
- Weakest family: `menu` in the prod snapshot. It is cleaner than the earlier three-column attempt, but it still reads like a generic closing block with too much explanatory text and not enough urgency.
- Worst failure modes still present: the copy still sounds polished instead of spoken, `blog` and `contact` are too abstract for a fast close, and the section still risks feeling like a routing table rather than a decisive next step.
- Most promising round-2 adjustment: keep the launcher grammar, cut the surrounding prose hard, and make one route visually primary while the other two become smaller secondary exits.

## Round 2 Readout

- Closest variant: `launcher` is still the best direction, but the prod `menu` variant is now closer on readability because it trims the prose and exposes the three exits more directly.
- What still feels wrong: the section still has three same-weight choices, the `blog`/`contact` labels remain too generic, and the prompt-plus-list structure still reads as a UI pattern instead of a single decisive close.
- Round-3 adjustment: collapse the CTA to one primary command and two subordinate text links, with only one short kicker line above it and no extra explanatory paragraph.
