# dioxus-app

A Dioxus 0.7 app for the web, desktop and mobile, built by dx, with Tailwind 4.3.4 and the ndekoui theme.

## Run it

You need Rust 1.88 with the `wasm32-unknown-unknown` target, and dx 0.7.10.

- `dx serve` serves the web app and reloads it on each change. `dx serve --platform desktop` opens it in a desktop window.
- `dx build --platform web` or `dx build --platform desktop` builds it once.

dx turns Tailwind on because `tailwind.css` sits at the root, and writes `assets/tailwind.css` on each build. dx 0.7 downloads Tailwind v4.1.5 for that. To build with 4.3.4, the version ndekoui uses, set `NO_DOWNLOADS=1` and put these on your `PATH`: the standalone `tailwindcss` 4.3.4, `wasm-bindgen` at the lockfile's version and `esbuild` 0.27.3. dx then runs them instead of downloading its own.

dx's `--platform ios` and `--platform android` need Xcode or the Android SDK, and Rust's targets for them. This starter has not been run on a phone yet.

## Files

- `src/main.rs`: the app. Its script follows the system's light or dark setting.
- `tailwind.css`: Tailwind, the ndekoui theme, and the fonts and base styles of ndekoui's site.
- `ndeko.css`: the ndekoui theme, generated from ndekoui. Keep your own styles in `tailwind.css`.
- `assets/tailwind.css`: the stylesheet dx writes. The starter keeps it empty, so the app compiles before the first build.
- `Dioxus.toml`: dx's settings.
