# leptos-csr

A Leptos 0.8 app that runs in the browser, built by Trunk, with Tailwind 4.3.4 and the ndekoui theme.

## Run it

You need Rust with the `wasm32-unknown-unknown` target and Trunk 0.22.

- `trunk serve --open` builds the app, serves it and reloads it on each change.
- `trunk build` writes the site to `dist/`.

Trunk runs Tailwind 4.3.4, the version `Trunk.toml` sets.

## Files

- `src/main.rs`: the app.
- `style/main.css`: Tailwind, the ndekoui theme, and the fonts and base styles of ndekoui's site.
- `style/ndeko.css`: the ndekoui theme, generated from ndekoui. Keep your own styles in `main.css`.
- `index.html`: the page Trunk fills. Its script follows the system's light or dark setting.
