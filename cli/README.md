# ndekoui

UI components for Rust apps, in Leptos, Dioxus and GPUI. The command copies their source into your project, with everything they need, and the files become your own code.

[Website](https://rs.ndekocode.dev) · [Components](https://rs.ndekocode.dev/components) · [Documentation](https://rs.ndekocode.dev/docs) · [GitHub](https://github.com/NdekoCode/ndekoui-rs)

```bash
cargo install ndekoui
ndekoui init
ndekoui add button
```

The first command runs once per machine. With Node.js there is nothing to install: `npx ndekoui add button` fetches the command and runs it. `pnpm dlx`, `yarn dlx` and `bunx` work too.

## Frameworks

| Framework | Versions | Styled with |
| --- | --- | --- |
| [Leptos](https://leptos.dev) | 0.8.14 or later in 0.8 | Tailwind CSS 4 |
| [Dioxus](https://dioxuslabs.com) | 0.7.2 or later in 0.7 | Tailwind CSS 4 |
| [GPUI](https://www.gpui.rs) | 0.3.0 | Rust, with no CSS |

Projects in the 2021 and 2024 editions of Rust both work. Leptos and Dioxus need Rust 1.88, and GPUI needs 1.100.

## Commands

| Command | What it does |
| --- | --- |
| `init` | Makes a project, or sets up the one you are in |
| `add <item>` | Copies an item, with everything it needs |
| `update` | Brings your items to the latest version, and keeps the files you changed |
| `info` | Shows the versions, your items and whether an update exists |
| `search <words>` | Finds an item by what it does |
| `list` | Lists every item |
| `view <item>` | Prints the source of an item |
| `docs <item>` | Gives the address of its page |
| `mcp init --client claude` | Connects Claude Code. `cursor`, `vscode` and `codex` work too |
| `build`, `check` | Make a registry of your own, and verify it |

`ndekoui <command> --help` shows the options, with examples.

## Documentation

- [Installation](https://rs.ndekocode.dev/docs/installation), with the supported versions
- [Every command](https://rs.ndekocode.dev/docs/cli)
- [Components](https://rs.ndekocode.dev/components), [blocks](https://rs.ndekocode.dev/blocks) and [templates](https://rs.ndekocode.dev/templates)
- [Themes](https://rs.ndekocode.dev/themes), and [how to write your own](https://rs.ndekocode.dev/docs/theming)
- [GPUI](https://rs.ndekocode.dev/docs/gpui)
- [Registries of your own](https://rs.ndekocode.dev/docs/registry)
- [AI editors, over MCP](https://rs.ndekocode.dev/docs/mcp)
- [Changelog](https://rs.ndekocode.dev/docs/changelog)

The licence is MIT.
