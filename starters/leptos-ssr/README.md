# leptos-ssr

A Leptos 0.8 app that Axum renders on the server and the browser then takes over, built by cargo-leptos, with Tailwind 4.3.4 and the ndekoui theme.

## Run it

You need Rust with the `wasm32-unknown-unknown` target and cargo-leptos 0.3.12.

- `LEPTOS_TAILWIND_VERSION=v4.3.4 cargo leptos watch` builds the app, serves it at http://127.0.0.1:3000 and rebuilds it on each change.
- `LEPTOS_TAILWIND_VERSION=v4.3.4 cargo leptos build` builds it once, into `target/`.

cargo-leptos runs the `tailwindcss` it finds on your `PATH`. Without one, it downloads the version that `LEPTOS_TAILWIND_VERSION` names, or v4.2.1 when the variable is not set. It reads the variable from your shell only: a `.env` file or the `[env]` table of `.cargo/config.toml` does not reach it.

## Files

- `src/app.rs`: the app, and the page the server sends around it. The page's script follows the system's light or dark setting.
- `src/main.rs`: the server.
- `src/lib.rs`: the browser side, which takes over the page the server rendered.
- `style/main.css`: Tailwind, the ndekoui theme, and the fonts and base styles of ndekoui's site.
- `style/ndeko.css`: the ndekoui theme, generated from ndekoui. Keep your own styles in `main.css`.
- `Cargo.toml`: the dependencies, and the cargo-leptos settings under `[package.metadata.leptos]`.
