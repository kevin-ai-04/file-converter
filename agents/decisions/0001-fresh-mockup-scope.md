# 0001 — Fresh mockup scope

Status: Accepted — 2026-07-21

## Decision

Restart the active project as a minimal Tauri v2, Rust 2024, and vanilla web shell. Preserve the former implementation in `archive/v1`. Build only the landing page and appearance Settings experience before reintroducing converter behavior.

The visual direction combines Readwise Reader's editorial warmth with Raycast's polished interaction details. The landing uses two equal cards, violet is the accent, and the appearance controls are functional while conversion entry points remain a mockup.

## Consequences

- Old backend dependencies and contracts are not active project dependencies.
- Product and architectural decisions are documented from scratch under `agents`.
- Future conversion work requires a separate scope decision and contract design.
