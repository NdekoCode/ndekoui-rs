# ndekoui-rs

The Rust edition of [ndekoui](https://ui.ndekocode.dev): the same components, blocks and templates, with the same look and the same micro-interactions, for Leptos and for Dioxus.

Items install the shadcn way. A command copies the source of an item into your project, and AI editors reach the same catalogue through MCP.

## Status

Nothing is ready to install yet. The repository holds the groundwork: the theme and the 257 icons, generated from ndekoui, and the four starters: Leptos in the browser, on a server and in a Tauri app, and Dioxus. It also holds `cn`, which merges an item's classes with the ones you pass, as ndekoui's `cn` does. Besides the theme, the registry now holds `cn`, the button, the reduced motion setting and the motion presets the items share. Those presets play in CSS, and their springs follow the curves motion draws for ndekoui. An element can enter and leave the page with them, as ndekoui's `AnimatePresence` plays it, and so can the rows of a keyed list, in the order motion gives them. A leaving row can also step out of the flow at once, pinned where it stood, as `mode='popLayout'` plays it, which is how ndekoui swaps one icon for another. They all render on the server as ndekoui's do. `cargo ndekoui init` sets a Leptos or Dioxus project up with it, `add` brings a colour preset in with its import line, and `list` shows the items. `cargo ndekoui mcp` lets AI editors search the items, read one and get the command that installs it, and `cargo ndekoui mcp init` sets Claude Code, Cursor, VS Code or Codex up to start it. Each reads the registry from a folder on disk or from an address. The public address serves nothing until the site publishes the registry. The first item, the button, is written in both flavours, on a headless part that follows Base UI's button, and renders the same markup as ndekoui's on the server. `cargo ndekoui add button` writes it into a project, with the `mod` lines that declare it and the crate it needs in `Cargo.toml`. That crate comes from this repository through git, at the tag of its version, so the button installs for real once the repository is published with that tag. The second item, `animated-size`, is a box whose height or width follows its content on ndekoui's spring, such as a summary that opens to its full text. The Dioxus items are also laid out for `dx components add`, which will read them from this repository once it is published. A Leptos gallery, built with Trunk, lists the ported primitives on a catalogue page and shows each alone on a page of its own, as ndekoui's site does. A Dioxus gallery shows them the same way. `parity.json` tracks each item against its React original.

## Flavours

- **Leptos** for the web, and for desktop and mobile through Tauri 2.
- **Dioxus** for its own web, desktop and mobile apps.

How the project is built, and why, is in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). How an item is ported from React is in [docs/PORTING-GUIDE.md](docs/PORTING-GUIDE.md).

## Licence

MIT, like ndekoui. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
