# Architecture

## Runtime shape

The project is a Tauri v2 desktop shell with a static vanilla web frontend and a deliberately empty Rust backend.

```text
file-converter/
├── agents/                 durable product and engineering context
├── archive/v1/             preserved previous implementation
├── src/                    HTML, CSS, and browser-side shell behavior
└── src-tauri/              minimal native Tauri host
```

## Frontend responsibilities

- Render the landing and Settings views.
- Navigate between those views without a router dependency.
- Resolve and persist the appearance preference.
- React to operating-system appearance changes when System is selected.
- Keep Docs and Media entry points visibly non-functional during the mockup milestone.

## Native responsibilities

For this milestone, Rust only starts the Tauri window. No commands, filesystem capabilities, background workers, or converter libraries are registered.

## State

The only persisted state is the appearance identifier in `localStorage` under a versioned key. View state remains in memory and resets to the landing page at launch.

## Future boundary

Conversion work must be introduced behind typed Tauri commands. Long-running work should live in Rust and expose progress/cancellation state; it must not block the frontend event loop. Those contracts should be documented before implementation.
