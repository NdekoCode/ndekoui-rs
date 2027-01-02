# ndekoui

UI components for Rust apps, in Leptos, Dioxus and GPUI, and for React. The command copies their source into your project, and the files become your own code.

[Website](https://rs.ndekocode.dev) · [Components](https://rs.ndekocode.dev/components) · [Documentation](https://rs.ndekocode.dev/docs) · [GitHub](https://github.com/NdekoCode/ndekoui-rs)

```bash
npx ndekoui init
npx ndekoui add button
```

`pnpm dlx ndekoui`, `yarn dlx ndekoui` and `bunx ndekoui` do the same. With Cargo: `cargo install ndekoui`.

The command reads your `Cargo.toml` and takes the version of each item for your framework. Without a project, `init` makes one: Leptos in the browser, Leptos with a server, Leptos in a Tauri window, Dioxus or GPUI.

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

`npx ndekoui <command> --help` shows the options, with examples.

## In a GPUI project

GPUI draws native desktop windows, so there is no Tailwind to set up. `init` adds the crates and prints the calls that your entry file misses. `add` then works as it does elsewhere. The [GPUI guide](https://rs.ndekocode.dev/docs/gpui) goes through it.

## In a React project

The same command works there, on the [React edition](https://ui.ndekocode.dev). `init`, `add`, `list` and `info` run shadcn's CLI, and `mcp init` connects your editor to the MCP server of that edition.

## Documentation

- [Installation](https://rs.ndekocode.dev/docs/installation), with the supported versions
- [Every command](https://rs.ndekocode.dev/docs/cli)
- [Components](https://rs.ndekocode.dev/components), [blocks](https://rs.ndekocode.dev/blocks) and [templates](https://rs.ndekocode.dev/templates)
- [Themes](https://rs.ndekocode.dev/themes), and [how to write your own](https://rs.ndekocode.dev/docs/theming)
- [GPUI](https://rs.ndekocode.dev/docs/gpui)
- [Registries of your own](https://rs.ndekocode.dev/docs/registry)
- [AI editors, over MCP](https://rs.ndekocode.dev/docs/mcp)
- [Changelog](https://rs.ndekocode.dev/docs/changelog)

Builds exist for macOS and Linux (arm64 and x64) and for Windows (x64). The licence is MIT.
