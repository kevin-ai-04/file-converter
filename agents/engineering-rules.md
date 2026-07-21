# Engineering rules

## Scope discipline

- Do not add conversion functionality during the mockup milestone.
- Do not copy backend modules or dependencies from `archive/v1` without a new reviewed decision.
- Keep dependencies minimal; prefer platform capabilities and small local modules.

## Frontend

- Use semantic HTML before adding ARIA.
- Keep theme values in CSS custom properties.
- Keep PDF preview theming isolated from application appearance variables.
- Avoid inline scripts and styles so the desktop content security policy stays strict.
- Every new interaction must be keyboard operable.

## Rust and Tauri

- Keep the native host command-free until a product workflow is approved.
- Grant only capabilities required by current behavior.
- Run `cargo fmt` and `cargo check` after Rust changes.

## Verification

For interface changes:

1. Build the frontend through `npm run build`.
2. Inspect the landing and Settings views at the minimum and default window sizes.
3. Verify System, Light, Dark, and Reading appearances.
4. Verify keyboard focus and reduced-motion behavior.
5. Confirm Docs and Media do not imply completed conversion functionality.
