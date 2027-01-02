---
name: ndekoui
description: Build interfaces in Rust with ndekoui, for Leptos, Dioxus and GPUI. Use when a project depends on leptos, dioxus or gpui and the task is to add, change or compose a component, a block, a page or a theme, or when the user names ndekoui, `ndekoui add` or a registry of Rust components.
---

# ndekoui

ndekoui is a registry of components whose source is copied into the project. An installed file belongs to the project, and you may edit it.

## Before you write a component

1. Read `Cargo.toml`. `leptos`, `dioxus` or `gpui` in `[dependencies]` is the framework. In a workspace, work in the member that has it.
2. Look at `src/components`. What is installed already is there, with the primitives in `src/components/ui`.
3. Search before you write: `ndekoui search date range picker`. Prefer a block or a template over assembling components by hand.
4. Read the item: `ndekoui view <item>`.
5. Install it: `ndekoui add <item> <item>`. One command takes several items.

If `ndekoui` is missing, `npx ndekoui` runs it without an install. The user installs it with `cargo install ndekoui`.

Without a project, `ndekoui init <name> --template leptos|leptos-ssr|leptos-tauri|dioxus|gpui` makes one. It asks for what is missing in a terminal only, so give both. In a project, `ndekoui init` comes first: it adds the theme and the Tailwind setting, or GPUI's crates. When it prints lines to add, put them in the file that starts the app.

## Commands

| Command | Use |
| --- | --- |
| `ndekoui search <words>` | Find an item by what it does |
| `ndekoui list` | List every item |
| `ndekoui view <item>` | Print its source, its crates and the items it needs |
| `ndekoui add <items> --dry-run` | Show what an install would write |
| `ndekoui add <items>` | Install, with what they need |
| `ndekoui info` | Show the versions, the installed items and whether an update exists |
| `ndekoui update --diff` | Show what an update would change, and write nothing |
| `ndekoui update` | Update the items and the crate. Files the project changed stay |
| `ndekoui docs <item>` | Give the address of the item's page |

- A file the project has changed is kept. Never pass `--overwrite` without asking: it replaces the user's work. This holds for `add` and `update`.
- The command writes the `mod` lines and the crates. Do not write them by hand.
- `@acme/price-tag` is an item of a registry named in `Cargo.toml`, or in ndekoui's directory. The command says when an item does not come from ndekoui: show that to the user, and read the source first.

## Colours and sizes

- Use the tokens of the theme, never a fixed colour: `bg-primary text-primary-foreground`, `bg-card`, `text-muted-foreground`, `text-destructive-ink`.
- A surface token goes with its `-foreground` twin. Text in the main colour on the page is `text-primary-ink`.
- Do not write `dark:` variants for colours a token covers: the tokens change by themselves.
- In GPUI there are no classes. Read `ndekoui_gpui::theme::theme()` and use its fields, such as `theme.primary`.

## Composing

- Keep the installed files as they are, and compose around them. Edit one when the user asks for a change inside it.
- Replace the sample data with the project's. Keep the loading, empty and error states.
- Give every control a name that a screen reader can say.
- The components read the reduced-motion setting already. Do the same for motion you add.

## After an install

1. `cargo check`, for the target of the app: `--target wasm32-unknown-unknown` in the browser.
2. Look at the page in light and in dark, and at 375 pixels wide.
3. Tell the user which items you installed, and what you wrote yourself.

## More

- Guides: https://rs.ndekocode.dev/docs
- MCP server, to search from the editor: `ndekoui mcp init --client claude`, or `cursor`, `vscode`, `codex`.
