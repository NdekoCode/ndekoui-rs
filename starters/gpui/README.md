# gpui-app

A GPUI 0.3 app for macOS, Windows and Linux, with the ndekoui theme.

## Run it

You need the latest stable Rust. On macOS, install Xcode's command line tools. On Linux, install the packages GPUI needs to build for Wayland and X11.

- `cargo run` opens the window.
- `cargo build --release` builds the program in `target/release`.

This starter has not been run on Windows or Linux yet.

## Files

- `src/main.rs`: the app. It starts `gpui_base`, applies the theme, follows the system's light or dark setting, and wraps the view in `Root`, which the keyboard and the dialogs need. The view ends with `window_layers()`, which speaks to screen readers. `PublicFiles` reads the pictures that some items bring into `public`, in this project: to send the app to someone else, put that folder in the app and give its new place.
- `Cargo.toml`: GPUI and the crates the items use, each at the version they were written for.

`ndekoui add theme-indigo` changes the preset named in `src/main.rs`. The other presets are in `ndekoui list`.
