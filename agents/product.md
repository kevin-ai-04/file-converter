# Product

## Promise

File Converter is a calm, local-first Windows desktop utility for document and media workflows. It should make the next action obvious without presenting a dense toolbox up front.

## Current milestone

The current milestone is an interactive interface mockup only:

- A landing page titled **File Converter**.
- Two prominent choices: **Docs** and **Media**.
- A Docs submenu with **Edit PDFs** and **Convert Files** entry points.
- A collapsible Settings drawer on the right.
- Four appearance choices: System (default), Light, Dark, and Reading.
- Persistent Serif/Inter font and Small/Default/Large text-size choices.
- Browser and mouse Back/Forward navigation between views.
- Responsive desktop layout and polished transitions.

Settings controls, drawer behavior, Docs navigation, and Back/Forward history are real shell behavior. File selection, previews, conversion, queues, output settings, and filesystem operations are intentionally absent.

## Product principles

1. Start simple. Reveal detailed tools only after a user chooses Docs or Media.
2. Feel native. Layout, focus, motion, and resizing must suit a desktop window.
3. Stay quiet. Prefer warm surfaces, clear typography, and restrained violet emphasis.
4. Keep files local. Future conversion work should not require uploading user files.
5. Protect document fidelity. Appearance themes must never recolor PDF preview content.

## Current non-goals

- Working Docs or Media workflows.
- Drag and drop.
- Backend conversion commands.
- FFmpeg or document-processing dependencies.
- Installer production or auto-updates.
