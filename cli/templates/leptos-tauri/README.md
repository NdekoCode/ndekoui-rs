# leptos-tauri

A Tauri 2 app whose window shows a Leptos 0.8 page, built by Trunk, with Tailwind 4.3.4 and the ndekoui theme.

## Run it

You need Rust 1.90 with the `wasm32-unknown-unknown` target, Trunk 0.22, the Tauri CLI 2 and the system dependencies Tauri lists for your platform.

- `cargo tauri dev` starts `trunk serve`, then opens the app window, which reloads on each change.
- `cargo tauri build` builds the page with `trunk build --release`, then the app and its installers.

Tauri's `cargo tauri android init` and `cargo tauri ios init` create the mobile projects. This starter has not been run on a phone yet.

## Files

- `src/main.rs`: the page.
- `index.html`, `style/main.css` and `style/ndeko.css`: as in the `leptos-csr` starter. The script in `index.html` follows the system's light or dark setting.
- `Trunk.toml`: Tailwind's version, and the address Tauri waits for in development.
- `src-tauri/tauri.conf.json`: the window, the page's address and the build commands. `security.csp` is unset, as in Tauri's own template: set a content security policy before you ship.
- `src-tauri/capabilities/`: what the page may ask of the app.
- `src-tauri/icons/`: the app icons, drawn from the ndekoui mark. `cargo tauri icon <your image>` replaces them.
