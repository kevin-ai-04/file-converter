# Architecture

## Runtime shape

The project is a Tauri v2 desktop shell with a static vanilla web frontend and a deliberately empty Rust backend.

```text
file-converter/
|-- agents/                 durable product and engineering context
|-- archive/v1/             preserved previous implementation
|-- src/                    HTML, CSS, fonts, and shell behavior
`-- src-tauri/              minimal native Tauri host
```

## Frontend responsibilities

- Render the landing view, Docs submenu, and Settings drawer.
- Navigate views with the browser history API so UI and physical mouse Back/Forward controls stay aligned.
- Resolve and persist appearance, font, and text-size preferences.
- React to operating-system appearance changes when System is selected.
- Keep Edit PDFs, Convert Files, and Media conversion actions visibly non-functional during the mockup milestone.

## Native responsibilities

For this milestone, Rust only starts the Tauri window. No commands, filesystem capabilities, background workers, or converter libraries are registered.

## State

Appearance, font, and text-size identifiers are stored in `localStorage` under versioned keys. View navigation uses same-document browser history and resets to the landing page at launch. The Settings drawer is transient UI state and is not added to history.

## Future boundary

Conversion work must be introduced behind typed Tauri commands. Long-running work should live in Rust and expose progress/cancellation state; it must not block the frontend event loop. Those contracts should be documented before implementation.
