# Design system

## Direction

The visual language blends Readwise Reader's calm editorial character with Raycast's crisp desktop polish. It should feel warm and focused rather than corporate, glass-heavy, or dashboard-like.

## Typography

- Serif preference: Georgia-based editorial headings with Segoe UI interface copy.
- Inter preference: bundled Inter Variable throughout headings and interface copy.
- Text size offers Small, Default, and Large shell scales.
- Font and text-size settings must not affect rendered PDF pages.
- Use generous line height and keep paragraphs narrow.

## Layout

- Center the landing content within a fluid max-width container.
- Present Docs and Media as two equal, large cards above 760 px.
- Stack the cards below 760 px without losing hierarchy.
- Maintain comfortable breathing room as the window shrinks.

## Color

- Violet is the sole primary accent.
- Light mode uses warm white and ink rather than pure white and black.
- Dark mode uses charcoal-plum surfaces rather than blue-black.
- Reading mode uses parchment and muted brown text to reduce glare.
- Status colors should not compete with the violet accent.

## Appearance behavior

- System is the default and follows `prefers-color-scheme` live.
- Explicit Light, Dark, and Reading choices override the operating system.
- Store appearance, font, and text-size choices locally.
- PDF preview surfaces must be isolated with fixed neutral colors and `color-scheme: light`; themes may affect preview chrome but never rendered pages.

## Motion

- Use opacity and short vertical movement for page changes.
- Use spring-like easing for hover and selection feedback.
- Avoid continuous decorative animation.
- Honor `prefers-reduced-motion` by removing non-essential transitions.

## Accessibility

- All icon-only controls require accessible names.
- Keyboard focus must always be visible.
- Theme choices use buttons with `aria-pressed` state.
- Do not communicate selection with color alone.
- Target at least WCAG AA contrast for interface text.
