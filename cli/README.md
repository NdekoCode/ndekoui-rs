# ndekoui

The command of [ndekoui-rs](https://rs.ndekocode.dev), a UI library for Leptos and Dioxus with Tailwind CSS 4, and for GPUI. It copies the source of an item into your project, with everything the item needs.

It works with Leptos 0.8.14 or later in 0.8, Dioxus 0.7.2 or later in 0.7, and GPUI 0.3.0, in the 2021 and 2024 editions. Leptos and Dioxus need Rust 1.88, GPUI needs 1.100.

```bash
cargo install ndekoui
ndekoui init
ndekoui add button
```

The first command runs once per machine. `init` makes a project, or sets up the one you are in. With Node.js there is nothing to install: `npx ndekoui add button` fetches the command and runs it. `pnpm dlx`, `yarn dlx` and `bunx` work too.

- `ndekoui init` makes a Leptos, Dioxus or GPUI project, or adds what yours is missing.
- `ndekoui add <item>` copies an item. It reads your `Cargo.toml` and takes the version for your framework.
- `ndekoui list` shows the items.
- `ndekoui mcp init` connects Claude Code, Cursor, VS Code or Codex to the catalogue.

The items and their documentation are at [rs.ndekocode.dev](https://rs.ndekocode.dev). The source is on [GitHub](https://github.com/NdekoCode/ndekoui-rs), under the MIT licence.
