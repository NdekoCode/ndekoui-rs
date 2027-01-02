# ndekoui-rs

The Rust edition of [ndekoui](https://ui.ndekocode.dev): the same components, blocks and templates, with the same look and the same micro-interactions, for Leptos, for Dioxus and for GPUI.

Items install the shadcn way. A command copies the source of an item into your project, and AI editors reach the same catalogue through MCP.

## Install

```bash
cargo install ndekoui
ndekoui init
ndekoui add button
```

The first command runs once per machine. The other two run in your Leptos, Dioxus or GPUI project. Leptos and Dioxus need Tailwind CSS 4; GPUI needs no stylesheet.

It works with Leptos 0.8.14 or later in 0.8, Dioxus 0.7.2 or later in 0.7, and GPUI 0.3.0, in the 2021 and 2024 editions. Leptos and Dioxus need Rust 1.88, GPUI needs 1.100.

## Status

Every item of ndekoui at commit `02233b0` is written for Leptos and for Dioxus: 842 components, 150 blocks and 21 templates, with the primitives and the 67 animated components they stand on. On top of them come 422 items written for this library first: 334 components, 35 blocks, 24 templates and 29 primitives. `navbar-21` and the timer ring came from ndekoui later. A text style for Markdown, `typeset`, comes beside them for Leptos and Dioxus. The registry holds 1,641 items for Leptos, as many for Dioxus, and 1,640 for GPUI.

The current version is 0.2.2. The site and the registry are at [rs.ndekocode.dev](https://rs.ndekocode.dev). The crates the items need come from this repository through git, at the tag of their version.

- `ndekoui init` makes a Leptos, Dioxus or GPUI project, or sets yours up, `add` copies an item with everything it needs, `list` shows the items, `search` finds one by what it does and `view` prints its source.
- `ndekoui update` brings the items you have to the latest version and keeps the files you changed. `--diff` shows the changes first, and `info` says what the project has.
- `ndekoui build` makes a registry of your own, `check` verifies it, and a project installs from it by name: `ndekoui add @acme/price-tag`. The names in `registries.json` work in every project. A GitHub repository can be a registry too. The [registry guides](https://rs.ndekocode.dev/docs/registry) go through it.
- `ndekoui mcp` lets AI editors search the items, read one and get the command that installs it. `ndekoui mcp init` sets Claude Code, Cursor, VS Code or Codex up to start it. The same tools are online at `https://rs.ndekocode.dev/mcp`, for an editor that connects to an address.
- The Dioxus items are also laid out for `dx components add`, in `dist/dx`.
- One site shows everything in Leptos and in Dioxus: the home page, the lists, the full pages, the themes and the documentation. A switch in its bar draws every page with one or the other. With GPUI chosen there, GPUI draws the items itself and the code windows open on their GPUI version. `cargo xtask build-site` puts it together.
- The commands are the same for the three frameworks. `ndekoui` reads the project's `Cargo.toml` and takes the version that fits.
- Five starters are in `starters`: Leptos in the browser, on a server and in a Tauri app, Dioxus, and GPUI. A sixth, `starters/registry`, is a registry to copy.
- `skills/ndekoui` is a skill for AI editors, and `registries.json` lists the registries that work with the command.

`parity.json` tracks each item against its React original, check by check.

## Flavours

- **Leptos** for the web, and for desktop and mobile through Tauri 2.
- **Dioxus** for its own web, desktop and mobile apps.
- **GPUI** for native desktop apps, with no browser and no CSS. It is the youngest of the three.

How the project is built, and why, is in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). How an item is ported from React is in [docs/PORTING-GUIDE.md](docs/PORTING-GUIDE.md).

## Media of the site

The Mixkit clips, portraits, scenes and covers that the site shows are not in this repository, since their licence does not cover handing the files out. A site built from here works without them and leaves their places empty. No item you install needs them.

## Licence

MIT, like ndekoui: see [LICENSE](LICENSE). It draws on other open-source projects, which [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) names.
