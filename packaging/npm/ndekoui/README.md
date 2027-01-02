# ndekoui

Adds [ndekoui](https://rs.ndekocode.dev) components to your project. The command looks at the project and takes the version that fits: Leptos, Dioxus, GPUI or React. The source is copied in and becomes your own code.

```bash
npx ndekoui init
npx ndekoui add button
```

`pnpm dlx ndekoui`, `yarn dlx ndekoui` and `bunx ndekoui` do the same. With Cargo: `cargo install ndekoui`.

In a Rust project:

- `init` lays the theme down beside your Tailwind CSS 4 input. A GPUI project has no Tailwind: there it adds the crates and prints the calls your entry file misses.
- `add <item>` copies an item with everything it needs. It reads your `Cargo.toml` to tell Leptos, Dioxus and GPUI apart.
- `list` shows the items.
- `mcp init --client claude` connects Claude Code to the catalogue. Cursor, VS Code and Codex work too.

In a React project, `init`, `add <item>` and `list` run shadcn's CLI on the React edition at [ui.ndekocode.dev](https://ui.ndekocode.dev), and `mcp init` connects your editor to its MCP server.

Builds exist for macOS and Linux (arm64 and x64) and for Windows (x64). The source is on [GitHub](https://github.com/NdekoCode/ndekoui-rs), under the MIT licence.
