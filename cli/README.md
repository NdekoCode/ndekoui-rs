# cargo-ndekoui

The command of [ndekoui-rs](https://rs.ndekocode.dev), a UI library for Leptos and for Dioxus with Tailwind CSS 4. It copies the source of an item into your project, with everything the item needs.

```bash
cargo install cargo-ndekoui
cargo ndekoui init
cargo ndekoui add button
```

The first command runs once per machine. The other two run in your project.

- `cargo ndekoui init` sets a Leptos or Dioxus project up.
- `cargo ndekoui add <item>` copies an item. It reads your `Cargo.toml` and takes the version for your framework.
- `cargo ndekoui list` shows the items.
- `cargo ndekoui mcp init` connects Claude Code, Cursor, VS Code or Codex to the catalogue.

The items and their documentation are at [rs.ndekocode.dev](https://rs.ndekocode.dev). The source is on [GitHub](https://github.com/NdekoCode/ndekoui-rs), under the MIT licence.
