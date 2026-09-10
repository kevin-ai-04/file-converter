# 0002 — Drawer preferences and history navigation

Status: Accepted — 2026-07-21

## Decision

Replace the full-page Settings view with a right-side collapsible drawer. Add persistent Serif/Inter font and Small/Default/Large text-size preferences. Bundle Inter locally under the SIL Open Font License.

Use same-document browser history for Home and Docs views. UI Back controls, browser navigation, and physical mouse Back/Forward buttons all operate on the same history entries. The drawer is transient and does not create a history entry.

## Consequences

- Docs can grow into a nested workflow without adding a router dependency yet.
- Appearance preferences remain independent of navigation.
- PDF rendering surfaces must continue to ignore application theme, font, and text-size variables.
- Inter's license remains beside the bundled font asset in `src/fonts`.
