# Architecture

ndekoui-rs is the Rust edition of ndekoui (<https://ui.ndekocode.dev>). It ships the same items, with the same look and the same motion, for Leptos and for Dioxus. It installs the shadcn way: a command copies the source of an item into your project from a registry, and AI editors reach that registry through MCP.

This document records how the project is built and why. The decisions come from the maintainer. The versions and the choices marked "phase 0" were checked on 2026-11-19.

## Two flavours, one design

- **Leptos** covers the web, plus desktop and mobile through Tauri 2. Tauri draws nothing itself: it shows a web page in a native window, and that page can be a Leptos app.
- **Dioxus** draws its own web, desktop and mobile apps.

Both flavours live in this repository. An item lands in both in the same change, with the same name, the same props, the same classes and the same motion. When one framework cannot carry an item, the gap is recorded with its reason, never skipped in silence.

## ndekoui is the source of truth

- Every item is ported from the React file at a known ndekoui commit.
- `parity.json` names the ndekoui commit the port follows, and holds one row per item (see "Parity record").
- The theme is generated from ndekoui's tokens and never retyped.
- An item that changes in ndekoui after its port goes back into the queue.

## Versions

Stable Rust only: no nightly toolchain and no nightly-only syntax. Each upgrade below is its own change.

| Piece | Version | Note |
| --- | --- | --- |
| Rust | stable, 1.100.0 on 2026-11-19 | the library crates need 1.88, the Tauri starter 1.90 |
| Leptos | 0.8.23 | with leptos_router 0.8.17, leptos_meta 0.8.7, leptos_axum 0.8.10 |
| Dioxus and its CLI (`dx`) | 0.7.10 | |
| Tauri and its CLI | 2.12.7 and 2.12.6 | |
| cargo-leptos | 0.3.12 | |
| Trunk | 0.22.2 | |
| wasm-bindgen and web-sys | 0.2.130 and 0.3.107 | |
| Tailwind | 4.3.4 | the version ndekoui locks, so both sides generate the same CSS; 4.3.5 is the latest |
| rmcp | 3.11.0 | the official MCP SDK for Rust |

Leptos 0.8.23 (no default features) and Dioxus 0.7.10 (the `lib` feature) were compiled together with one component each, for the host and for `wasm32-unknown-unknown`, on Rust 1.100.0.

## Build tools

- `dx`, `trunk`, `cargo-leptos` and `cargo-tauri` are installed once per machine, at the versions above. `dx`, `trunk` and `cargo-tauri` have prebuilt releases on GitHub. `cargo-leptos` 0.3.12 has none, so it installs with `cargo install --locked cargo-leptos --version 0.3.12`.
- `tailwindcss` 4.3.4 and `wasm-bindgen` 0.2.130 must match the project: Tailwind matches ndekoui's lock, and the `wasm-bindgen` command matches the `wasm-bindgen` crate in `Cargo.lock`. Both sit in one folder that the builds put first on `PATH`. When `Cargo.lock` moves to another wasm-bindgen, the command moves with it.
- `dx` runs with `NO_DOWNLOADS=1`, so it uses the tools on `PATH` instead of downloading its own.

## Layout

```text
crates/core        behaviour without a DOM: state machines, keyboard maps, positioning, spring and size math, class merge
crates/leptos      icons and headless parts for Leptos, on top of core
crates/dioxus      icons and headless parts for Dioxus, on top of core
registry/leptos/   ui, components, blocks, templates, hooks, lib: the files copied into projects
registry/dioxus/   the same tree for Dioxus
registry/theme/    generated from ndekoui's theme
dist/r/rs/         the registry built from these folders, one folder per flavour
dist/dx/           the Dioxus items in the layout of dx components
component.json     where dx starts reading this repository: it points at dist/dx
gallery/leptos     every item on its catalogue tile and on its own full page
gallery/dioxus     the same, built for the web
cli/               cargo-ndekoui
starters/          leptos-csr, leptos-ssr, leptos-tauri, dioxus
xtask/             sync-theme, sync-icons, sync-merge, build-registry, parity checks
parity.json        one row per item
```

A folder joins the workspace with its first real content. Today `crates/core`, `crates/leptos`, `crates/dioxus`, `cli`, `xtask`, `registry/theme`, `dist/r/rs`, `dist/dx`, `gallery/leptos`, `gallery/dioxus` and the four starters exist. `cargo xtask <task>` runs a task of `xtask`.

The crates are dependencies of the projects that install items, the way Base UI is a dependency of ndekoui's React files. The registry files are copied into those projects, the way shadcn copies a component. Every crate inherits `publish = false`: nothing goes to crates.io until the maintainer asks for it. Until then, an installed item reaches the crates through git, pinned to a tag of this repository.

## Tailwind 4, with the same class strings

- A Rust file keeps the class strings of the React file, written whole. Tailwind finds classes by reading the files, so a class assembled from pieces with `format!` never reaches the CSS.
- Variants become a Rust enum whose `match` returns a whole class string. The enum allows dead code, since an app uses only some of its values and a binary would warn about the others for good.
- Tailwind 4 reads `.rs` files on its own, since `rs` is one of its template extensions. It skips what `.gitignore` lists, so `target/` stays out, and it skips `.lock` files.
- A project that keeps items outside the folder Tailwind scans adds an `@source` line for them. The galleries do this for the registry folders.
- Items that `add` writes under `src/` need no `@source` line: each starter's build finds the classes of `src/components/ui/button.rs` on its own.
- Each build tool downloads its own Tailwind CLI, so the version is set for each one:
  - cargo-leptos: `LEPTOS_TAILWIND_VERSION=v4.3.4`, since its default is v4.2.1. It reads the variable from the shell only, never from a `.env` file or the `[env]` table of `.cargo/config.toml`, and it runs a `tailwindcss` found on `PATH` first, whatever its version;
  - Trunk: `tailwindcss = "4.3.4"` under `[tools]` in `Trunk.toml`, since its default is 4.3.3;
  - `dx` 0.7 downloads a CLI pinned at v4.1.5 and has no version setting, so the Dioxus builds run with `NO_DOWNLOADS=1` and a 4.3.4 `tailwindcss` on `PATH`. With `NO_DOWNLOADS=1`, dx 0.7.10 also needs `wasm-bindgen` and `esbuild` 0.27.3 on `PATH`: it stops when esbuild is missing.

## Theme

`registry/theme/` is written by `cargo xtask sync-theme` from ndekoui, at the commit in `parity.json`, and never edited by hand.

- `ndeko.css` is ndekoui's `registry/ndeko/styles/ndeko.css`, byte for byte: the light and dark tokens, the easings and keyframes, the hairlines, the materials and the reduced-motion switch. ndekoui builds its own `theme` registry item from that file.
- Each colour preset (`theme-indigo` and the eight others) becomes `<name>.css`, with the light and dark variables of ndekoui's `registry.json`, in the same order.
- `cargo xtask sync-theme --check` writes nothing, and fails when a file differs from ndekoui or ndekoui no longer has it.

A project imports the theme after Tailwind, then one preset at most, and makes `dark:` follow the `.dark` class, as ndekoui's site does:

```css
@import "tailwindcss";
@import "./ndeko.css";
@import "./theme-ocean.css";
@custom-variant dark (&:is(.dark *));
```

The theme sets no font: ndekoui's site sets `--font-sans` and `--font-mono` in its own stylesheet.

## Class merging

A component merges the classes a project passes with its own, so a later class replaces an earlier one of the same group: `rounded-md` replaces `rounded-full`. ndekoui does it with `cn`, which runs `clsx` and then tailwind-merge 3.7.0, extended with the hairline utilities of the theme.

ndekoui-rs has a `cn` of its own in `crates/core`, which `ndekoui_leptos::cn` and `ndekoui_dioxus::cn` re-export. It takes the class strings in order, `cn(&[&variant_classes, &caller_classes])`, skips the empty ones and returns what ndekoui's `cn` returns for the same strings. A condition is written in Rust: a part that does not apply is an empty string.

- The merge rules are tailwind-merge's, ported to Rust. A class drops out when a later class takes its group with the same variants, and a class also takes the groups it overrides: `p-3` replaces `px-2`. Variants match in any order, except arbitrary variants and order-sensitive ones such as `before`, which keep their place. Important classes (`p-2!`, or `!p-2` as in Tailwind 3) and plain ones never replace each other. Arbitrary values and properties, and postfixes such as `bg-black/50` and `text-lg/7`, find their group. A class Tailwind does not know stays.
- The 25 validators of tailwind-merge, which tell whether a value fits a group (numbers as JavaScript reads them, lengths, colours, shadows, images, labels such as `[length:...]`), are written out as plain string checks.
- The class groups are generated. `crates/core/src/merge/generated.rs` is written by `cargo xtask sync-merge --tailwind-merge <tarball>` and never edited by hand. The task reads the default config from the tailwind-merge tarball that ndekoui's `pnpm-lock.yaml` locks, and refuses a tarball whose SHA-512 differs from the lock. It calls the scales and puts the theme values in place, so the groups keep tailwind-merge's order: a later group takes a class that two groups list, and an earlier validator is tried first. It then adds the ten hairline classes of ndekoui's `cn`, read from `registry/ndeko/lib/utils.ts` at the commit in `parity.json`: `hairline-border` with the border widths, `hairline-t`, `-b`, `-l`, `-r`, `-x` and `-y` with the border width of their side, `hairline-divide-x` and `-y` with the divide widths, and `hairline-ring` with the ring widths. A construct the task cannot read, a validator `crates/core` does not port, or an extension that sets more than class groups stops it. Without `--tailwind-merge`, it prints the npm address of the locked tarball.
- `cargo xtask sync-merge --check` writes nothing, and fails when the file differs.
- `THIRD_PARTY_NOTICES.md` holds tailwind-merge's notice, and the top of the generated file names the package, its version and its copyright.

Why our own: the merge must agree with ndekoui's `cn` on every class of the catalogue, hairlines included, at the tailwind-merge version ndekoui locks. A dependency would also land in every project that installs an item.

## Behaviour: Base UI's, in our own headless layer

ndekoui's React parts sit on Base UI 1.9.0. The Rust parts reproduce its documented behaviour: keyboard maps, focus management, dismissal, typeahead, ARIA attributes and positioning.

- Logic that needs no DOM lives in `crates/core` as plain Rust state machines with unit tests. Each flavour wraps it in thin parts.
- A third-party crate is used instead only when it is maintained (a release in the last six months), licensed MIT or Apache-2.0, and passes the same keyboard checks. On 2026-11-19 no headless or positioning crate for Leptos or Dioxus met all three, so the layer is our own (phase 0).
- The button (phase 1): `ndekoui_core::button` holds the rules of Base UI 1.9.0's Button, the attributes for each element and state and what each press and key does. Each flavour's `Button` part draws a `<button>`, or an `<a>` when it gets `href`, and applies them. The caller's click, press and key handlers are props of the part, so it skips them while the button is disabled. Dioxus does not say whether a key event started on the button or inside it, so its part reads it as starting on the button, and the click a key makes reaches the focused element through `document::eval`. A button inside a composite widget, such as a toolbar, gets its rules with that widget.
- Positioning (phase 0): the math lives in `crates/core`: placement, offset, flip, shift, arrow, available size and transform origin. Each flavour measures the anchor and the popup and hands the rectangles over. Leptos measures through web-sys (`getBoundingClientRect`). Dioxus measures through `MountedData::get_client_rect`, which works on web, desktop and mobile.

## Motion

ndekoui exists for its micro-interactions, so the port carries every one of them, with the timings and springs of section 7 of ndekoui's `docs/DESIGN-SYSTEM.md`.

- **CSS first.** Transitions, `@starting-style`, keyframes from the theme and `prefers-reduced-motion` carry press, presence, popups, glide and most travel. They cost nothing at rest and retarget when interrupted.
- **One shared module for the rest**: AnimatedSize, WordRoll, MotionNumber, drag with momentum, and an indicator that travels between elements.
- **No `web-sys` outside the browser.** Dioxus desktop and mobile run the Rust side outside the webview. Anything that reads or measures the page goes through Dioxus's element APIs (`onmounted`, `MountedData`) or a short `document::eval`, and behaves the same on web, desktop and mobile.
- **Reduced motion after mount.** The preference is read after mount, never during the first render, so the server render and the hydration agree (Leptos SSR, Dioxus fullstack). Movement drops and fades stay.
- `use_prefers_reduced_motion()`, from each flavour crate, is ndekoui's `usePrefersReducedMotion`. It gives `false` while a page is first drawn, then the system's setting, followed as it changes. One listener follows the setting for the whole page: a media query listener in Leptos, a page script started once in Dioxus. A component mounted later starts from the setting the page already knows, as `useSyncExternalStore` does after hydration. The registry lists it as `use-prefers-reduced-motion`, with no file of its own, as `utils`.
- **The motion math lives in `ndekoui-core`** and reaches the items through `ndekoui_leptos::motion` and `ndekoui_dioxus::motion`. It resolves a spring as motion 14.9.1 does, from a duration and a bounce or from its physics. It gives each transition what CSS needs to play it: a duration, and `cubic-bezier()` for a tween or, for a spring, the `linear()` curve motion hands the browser, sampled the same way. A presence is data, `PresenceMotion`: how the element looks as it enters, once it is in and as it leaves, with the transitions between those looks.
- **The `Presence` part plays a presence with CSS transitions**, from inline styles, in both flavours. The element first draws its `initial` look and is read, so the browser computes that look; it then takes its `animate` look with the transition, so each move starts from what the page drew. `height: auto` moves through the measured height of the content (`scrollHeight`). A leaving element stays in the page until a timer of its exit transition's length has run. A spring writes an `ease-out` declaration first, the timing motion hands engines without `linear()`. Items shown on the first render start at rest, as with `AnimatePresence initial={false}`, so the server render and the hydration agree. In Dioxus, the readings go through `MountedData` and the timer through `document::eval`.
- **A keyed list keeps its leaving rows where motion puts them.** `PresenceListState`, in `ndekoui-core`, holds the rows a list draws: the items in their new order, and each row whose key has gone right after the row it followed, as motion 14.9.1's `AnimatePresence` merges them. Once no row is leaving, the rows that have left go together. `use_presence_list` follows the items and hands each row a `PresenceRow`, which the row's component plays with `use_row_presence`, through the same driver as a single element. A row that has left stays at its exit look until the list drops it. Leptos follows the items in an effect and draws the rows with `For`; Dioxus follows them while it renders, as motion's diff does, and draws them with a keyed `for`.
- **A list that pops its leaving rows pins them where they stood.** With `PresenceMode::PopLayout`, as with motion's `mode='popLayout'`, a row that starts leaving is measured while the page still shows it in the flow: its computed size, its offsets in its offset parent and its place in the space it scrolls in, as motion 14.9.1's `PopChild` reads them. The pin is motion's: `position: absolute` with that width, height and top, and the left side, or the right one in a right-to-left page, all `!important`. Once the page shows the pin, the row's place is read again and the pin moves back by as much as popping moved it. `PopBox`, in `ndekoui-core`, holds that arithmetic. Leptos measures in the effect that follows the items, before it sets the rows, adds the pin to the row's inline style and corrects it in the next animation frame. Dioxus measures with a script it runs while the list renders, which Dioxus web runs before it writes the render to the page; the script pins the row with a rule in a `style` element, as motion does, since the render owns the inline style. Rows carry a `data-ndekoui-pop` mark once their element has mounted, so the list finds them, and the server render has none. `use_swap` is the list of one keyed value that most `popLayout` blocks play.
- **A list that waits draws its leaving rows alone.** With `PresenceMode::Wait`, as with motion's `mode='wait'`, a list whose keys go draws only its leaving rows until they have all left, then its items, which enter. A row whose key stays is dropped meanwhile and enters again with the items, as motion mounts it again. ndekoui's lists that wait hold one key at a time, and there the list draws what motion 14.9.1 draws. With several keys, motion can keep rows that have left in the page until the items change again; the list draws its items as soon as its leaving rows have left. In Dioxus, a row that has left draws the list again whenever the rows it draws change, since a waiting list swaps its rows without changing their count. `use_entering_presence_list` is a list whose first rows enter from their `initial` look, as `AnimatePresence` with `initial` left true: the server render draws them at that look, as motion's does.
- **A look can be CSS text, and a move can start late.** `Target`'s `css` holds properties given as text, such as `translateY(110%)`, written as they are and in the look's order ahead of the others, as motion writes a look's values in its object's order and a text value as it is; a transform given there replaces the one the offsets and the scale make. `PresenceMotion`'s `delay` and `exit_delay` are the transitions' `delay`: the CSS transition carries them, and the timer that ends a move counts them.
- **A box follows the size of its content.** `AnimatedSize` measures the border box of its content each time it changes: through a `ResizeObserver` in Leptos (`use_measured_size`, on web-sys), and through the content's `onresize` in Dioxus, which observes it on web, desktop and mobile. `size_style`, in `ndekoui-core`, writes the box's inline style: `height:auto;width:auto` until the content is measured, as motion's server render writes it, then the measured size on each side the axis moves, with a CSS transition on the spring's `linear()` curve, and `auto` on the other side, as motion keeps it. A move cut short starts again from where the box stands, without the speed motion's spring would keep.
- **An indicator travels between the choices of a group**, as motion's `layoutId` moves it. The active choice draws the indicator. When the choice changes, the leaving indicator is measured while the page still shows it, as motion measures it before React removes it, and the new one starts from that box. In Leptos, the condition that draws the indicator cleans its owner before the page loses the element, and the group keeps the box in a stored value. In Dioxus, a script runs while the indicator's component goes away, which Dioxus web runs before it writes the render to the page, and keeps the box in the page under the group's number; the element carries a `data-ndekoui-travel` mark once it has mounted, so the scripts find it and the server render has none. `travel_start`, in `ndekoui-core`, gives the transform the new indicator starts from: a move of its top left corner and a stretch of its sides, so each side goes from the last box to the new one along the transition, as motion's shared layout animation draws it, within motion's precision. The Dioxus script follows the same rules. The travel plays with the Web Animations API on `transform`, so the render keeps the element's inline style, and falls back to the spring's ease-out where `linear()` is missing. With reduced motion it lands at once, as motion's layout animations do under `MotionConfig reducedMotion='user'`.
- **The presets belong to the project.** ndekoui's `lib/motion-presets.ts` is a file each project owns and may tune, so its port is the `motion-presets` item, a `registry:lib` file. Each preset that moves keeps its reduced-motion fallback there, as in ndekoui: a spring becomes instant, and a presence that moves becomes a fade.

## Icons

ndekoui draws its icons from the free set of Hugeicons, behind Lucide-style names (`CheckIcon`, `XIcon`), stroke 1.75. ndekoui-rs keeps the 257 names of ndekoui's `registry/ndeko/lib/icons.tsx`, in `ndekoui_leptos::icons` and `ndekoui_dioxus::icons`. The icons live in the flavour crates, so an installed item gets them as a dependency, the way ndekoui's items depend on `@hugeicons/react`.

- `crates/<flavour>/src/icons/generated.rs` is written by `cargo xtask sync-icons --hugeicons <tarball>` and never edited by hand. The task reads `icons.tsx` at the commit in `parity.json`, and the `@hugeicons/core-free-icons` tarball that ndekoui's `pnpm-lock.yaml` locks. It refuses a tarball whose SHA-512 differs from the lock, and a package whose licence is no longer MIT. Without `--hugeicons`, it prints the npm address of the locked tarball.
- Each icon is an inline `<svg>` drawn as Hugeicons' React component draws it, with the same attributes in the same order: 24 pixels, `fill="none"` and `aria-hidden="true"` on the `<svg>`, `stroke="currentColor"` and the stroke width on every shape.
- Every icon takes the same props: `class`, `stroke_width` (1.75 when unset), `size` (24) and `fill` (`none`). Other attributes reach the `<svg>` through `attr:` in Leptos (`attr:style`), and as they are in Dioxus (`style`).
- `Icon` is the type of an icon component, to keep icons in a list, as ndekoui's `Icon` type does.
- `cargo xtask sync-icons --check` writes nothing, and fails when a file differs.
- `THIRD_PARTY_NOTICES.md` holds the Hugeicons notice, and the top of each generated file names the package, its version and its copyright.

## Installing: `cargo ndekoui`

The command is `cargo ndekoui` (crate `cargo-ndekoui`), so it never clashes with the npm `ndekoui` command. Its subcommands are `init`, `add`, `list`, `search`, `view`, `diff`, `update` and `mcp`.

- `init` detects the flavour from `Cargo.toml`, then adds the theme CSS and the helpers once. `init --starter <name>` creates a project from a starter.
- `add` writes the item's files and the files of the items it needs, and adds the `mod` lines.
- `add` merges the crate dependencies into `Cargo.toml` with `toml_edit`, keeping the formatting.
- `add` never overwrites a file the user changed unless `--overwrite` is given, and `--dry-run` prints the plan.
- `add` refuses any target path that leaves the project, and checks each file against the SHA-256 the registry gives.
- Registry files use `crate::` paths that match the layout `init` creates. When a project keeps its components elsewhere, `add` rewrites those paths: the Rust form of shadcn's aliases.

Today `cli/` holds `init`, `add`, `list` and `mcp` (see "MCP"). They read the public registry by default, or another address or a registry folder given with `--registry` (`dist/r/rs` in this repository). `init --starter`, the helpers, the rewrite of `crate::` paths and the other subcommands are not written yet.

- The project is the nearest `Cargo.toml` from the current folder up, or the one `--manifest-path` names. Its flavour is the framework its `[dependencies]` name, `leptos` or `dioxus`, under its own name or renamed with `package`. `--flavour` settles a manifest that names neither framework or both, and is refused when the manifest names the other one. Outside a project, `list` takes `--flavour`.
- A registry address is read over https, through ureq, with a 30 second timeout, ureq's limit of 10 MB a file and the user agent `cargo-ndekoui/<version>`, since the SHA-256 of a file only proves what the registry sent. Plain http is accepted from this machine only (`localhost`, `127.0.0.1` or `[::1]`), without a proxy, to check a copy of the registry before it is published. A 404 reads as a missing item or index.
- `add` takes each item, then the items it needs, each once and after the items it needs. An item names the items it needs by their public address (`https://ui.ndekocode.dev/r/rs/<flavour>/<name>.json`), which must be of the same flavour. The registry being read, at any address or in a folder, serves them from its own flavour folder.
- Before it writes anything, `add` checks every file. The target is a relative path of plain names, none of them hidden, so no `..`, no root and no `.git`. Each link on the way leads to a place inside the project. The content matches its SHA-256. No two items write different content to one target. When a check fails, the command stops and writes nothing.
- Each file then gets one action: `create` when the project has no file there, `same` when the file already holds the registry's content, `keep` when it differs, since it may hold the user's changes, and `replace` instead of `keep` with `--overwrite`. `--dry-run` prints the plan and writes nothing.
- The Tailwind input is the CSS file the build tool hands to Tailwind. `--tailwind-input` names it from the project folder. Otherwise, for Leptos, it is cargo-leptos's `tailwind-input-file` under `[package.metadata.leptos]`, then the `href` of the first `<link data-trunk rel="tailwind-css">` outside comments in Trunk's page (`target` under `[build]` in `Trunk.toml`, or `index.html`), from the page's folder. For Dioxus it is `tailwind_input` under `[application]` in `Dioxus.toml`, or else `tailwind.css` beside `Cargo.toml`. dx 0.7 runs Tailwind only when that file exists.
- `init` and `add` move each theme file beside the input, under its own name. A registry target that fails the checks stays as the registry gives it, so the plan refuses it.
- `init` lays down `theme`, and `add` the theme files of the items it is given. Both then add the lines the input lacks. `theme`'s import goes right after Tailwind's import. A preset's import goes after the last theme file the input imports, an earlier preset included, so the newest preset wins: the registry names each preset's file `theme-<name>.css`, which is how an earlier one is found. Then `@custom-variant dark (&:is(.dark *));` goes after the last import, unless the input has a `@custom-variant dark` of its own. A missing or empty input is created with Tailwind's import first. The input passes the same path and link checks as a file of an item, cannot be a theme file, and must import Tailwind 4 (`@import "tailwindcss"`, with options or not): neither command changes any other file. Its line endings stay. The input is checked before any file is written.
- When `add` lays a preset down and the input then imports more than one, `add` names them in the order of their last import and says that the last one wins where two set the same colour. It never removes an import: dropping a preset stays the user's call.
- `add` places theme files beside the input and Rust files at their target under `src/`, and refuses an item with any other file. The input is looked for only when the items bring theme files: `utils` brings a crate and no file, so a project without Tailwind can take it. `init` keeps to theme items, since it writes no `mod` lines and no crates.
- Each crate the items need joins `[dependencies]` through toml_edit, so the manifest keeps its comments, layout and line endings. Until the crates are published, the entry reaches this repository through git, at the tag of the crate's version: `ndekoui-leptos = { git = "https://github.com/NdekoCode/ndekoui-rs", tag = "v0.1.0" }`, with the features the items need, merged when several items need the crate.
- The entry goes in alphabetical order when the table already is, and last otherwise. A missing `[dependencies]` table is created.
- An entry the manifest already has for the crate, under its name or renamed with `package`, stays as it is, since it may point at a copy of the crate on purpose. `add` says so when it differs from the entry the items were written for.
- An item may need its flavour's crate only, as a plain version with plain feature names. Two items that need different versions of it are refused.
- Each Rust file becomes a module. `src/components/ui/button.rs` needs `pub mod button;` in `src/components/ui/mod.rs`, `pub mod ui;` in `src/components/mod.rs`, and `mod components;` in `src/main.rs`, or `pub mod components;` in `src/lib.rs` when the crate has a library, so the rest of the project can use it.
- A module's file is `src/components.rs` when the project has it, and `src/components/mod.rs` otherwise, created when missing. A project with both is refused, as Rust refuses it.
- A new line joins the file's first run of `mod` lines that no attribute sits on, in alphabetical order when the run keeps it. Without such a run it goes before the first `use` line, or else after the file's opening doc comments and attributes. The file keeps its line endings.
- `add` refuses a folder or file name that cannot name a module (`my-file.rs`, a keyword), a target that is the crate root, a module the file writes inline (`mod components { ... }`), an item that writes a module file itself, and a project with neither `src/lib.rs` nor `src/main.rs`.
- Until this repository is published with the tag, Cargo cannot fetch that entry, and a `[patch]` does not stand in for it, since Cargo still reads the git source it patches. To try an item before then, point the entry at a local copy: `ndekoui-leptos = { path = "<ndekoui-rs>/crates/leptos" }`.
- From this repository: `cargo run -p cargo-ndekoui -- init --registry dist/r/rs --manifest-path <project>/Cargo.toml`, then `add theme-ocean` or `add button` with the same options. With its binary on `PATH`, for example after `cargo install --path cli`, Cargo runs it as `cargo ndekoui`.

## Registry

- `cargo xtask build-registry` writes the registry into `dist/r/rs/<flavour>/`, for `leptos` and `dioxus`: one `<name>.json` per item and an `index.json`. The files are committed, in a commit of their own (`chore(registry): rebuild`). With `--check`, the task writes nothing and fails when a file differs or no longer belongs.
- ui.ndekocode.dev serves them at `/r/rs/leptos/<name>.json` and `/r/rs/dioxus/<name>.json` (phase 4).
- An item file is shaped like shadcn's `registry-item.json`, with ndekoui's field order:
  - `name`, `type`, `title` and `description`, from ndekoui's `registry.json` at the commit `parity.json` gives the item (`theme.commit` for the theme), never retyped;
  - `flavour`, `leptos` or `dioxus`, so the command line tool can refuse an item of the other flavour;
  - `dependencies`: the crates the item needs in a project, each with `name`, `version` (the crate's own version in this workspace, as a Cargo requirement) and `features`. The theme needs none;
  - `registryDependencies`: the full addresses of the items it needs, in the same flavour (`https://ui.ndekocode.dev/r/rs/leptos/theme.json`), from ndekoui's own;
  - `files`: for each file, its `path` in this repository, `type`, `target` in a project, `sha256` (of the content) and `content`;
  - `categories`, from ndekoui's `registry.json`.
- `index.json` holds `name` (`ndekoui`), `homepage`, `flavour` and `items`: each item with the same fields, in ndekoui's order (each item at the commit it follows), without `flavour` and without the files' content.
- The code items of each flavour are listed in `registry/<flavour>/items.toml`, with `crates`, the crates of this workspace each one needs, and `files = []` for an item whose code lives in those crates: `utils` is `cn`, which ships in `ndekoui-leptos` and `ndekoui-dioxus`. The list and `parity.json` agree: every row that is not a `gap` in the flavour is listed, and nothing else.
- A code item's files are ndekoui's, at the same place under `registry/<flavour>/` in snake_case with `.rs`: `registry/ndeko/ui/alert-dialog.tsx` is `registry/leptos/ui/alert_dialog.rs`. A `registry:ui` file lands at `src/components/ui/<name>.rs`, and a `registry:lib` file at `src/components/lib/<name>.rs`, where other items reach it as `crate::components::lib::<name>`. A folder `src/lib/` would hold a module `lib` beside the crate root of a library crate, `src/lib.rs`, as in the Leptos SSR starter. The other kinds of files get their places with their first items, and the task refuses them until then.
- An item's files reach this workspace through the flavour crate only, as [PORTING-GUIDE.md](PORTING-GUIDE.md) says, and name every crate the list gives them. The task refuses a file that names `ndekoui_core` or the other flavour's crate, and a listed crate that no file names, so the dependencies `cargo ndekoui add` writes match the code it copies.
- The registry holds every item `parity.json` lists, finished or not: the row says which checks passed. Phase 4 settles whether the published registry keeps the unfinished ones.
- A theme file lands beside the Tailwind input of the flavour's build tool, as in the starters: `style/ndeko.css` in a Leptos project, `ndeko.css` at the root of a Dioxus project, and each preset beside it.
- An item name becomes a file name, so it keeps to lowercase letters, digits and dashes, and `index` is left to the index.
- Today the registry holds the theme, its nine colour presets, `utils`, `use-prefers-reduced-motion`, `motion-presets`, `button` and `animated-size`.
- The Dioxus items are also written in the layout of `dx components`, so Dioxus users can stay in their own tool (phase 0). `dx components add` takes a registry with `--git <url>` and an optional `--rev`, or with `--path <dir>`. It reads the `component.json` there, follows its `members` to folders with their own `component.json`, and installs the folders that have no members. The same task writes that tree into `dist/dx/`, committed as well, and `--check` covers it, down to a file the tree should not hold.
  - The `component.json` at the repository root points at `dist/dx`, since dx starts reading a git registry at its root. `dist/dx/component.json` lists one folder per item.
  - dx copies an item's folder whole into a project's `src/components/<name>/`, then adds `pub mod <name>;` to `src/components/mod.rs`. So the name is a Rust module in snake_case (`accordion-01` is `accordion_01`), the item's code file is the folder's `mod.rs`, and each `component.json` keeps itself out of the copy with `exclude`. The path to another item is the one dx installs, `crate::components::<name>`, whatever the kind of its file: `crate::components::lib::motion_presets` becomes `crate::components::motion_presets`. An item of several files waits for its layout, and the task refuses it until then.
  - A theme item's folder holds its stylesheet and a `mod.rs` without code, which shows the lines that import it in `tailwind.css`: `@import "./src/components/theme/ndeko.css";` after Tailwind, with the dark variant, and a preset after it. The stylesheets stay out of `globalAssets`: dx copies those into `assets/` only from the copy of the registry the command names, so a theme that another item pulls in from another `--rev` would be refused.
  - An item without files is no component there: `utils` has no folder, and the items that need it list its crate.
  - `componentDependencies` name this repository at the release's tag, such as `{ "name": "theme", "git": "https://github.com/NdekoCode/ndekoui-rs", "rev": "v0.1.0" }`, since dx looks for a bare name in its own default registry. `cargoDependencies` take the crates from the same place, with `default_features: true`, without which dx adds `--no-default-features`.
  - dx adds a needed component only when its folder is missing, so later items leave an edited theme alone. Adding an item that is already there fails, unless `--force` replaces its folder. For setup, dx prints only the `mod components;` line that `main.rs` needs; the theme's `mod.rs` gives the rest.

## MCP

- The hosted ndekoui server (`/mcp`) gains an optional `framework` argument on `search_items`, `list_items`, `get_item`, `get_install_command` and `get_theme`: `react` (the default), `leptos` or `dioxus`. Nothing changes for today's callers.
- `cargo ndekoui mcp` serves the same tools over stdio with the official `rmcp` crate.
- `cargo ndekoui mcp init --client claude|cursor|vscode|codex` writes the configuration for that editor.

Today `cargo ndekoui mcp` serves the five tools, and `mcp init` writes the setting each editor reads to start it. The hosted `framework` argument is not written yet.

- The server is named `ndeko-ui-rs`, titled `ndekoui for Rust`. It keeps the hosted tools' names, arguments, answers and wording wherever they apply to Rust. It is read-only, and each tool says so in its annotations.
- It reads the registry the other commands read: the public one, or the address or folder that `--registry` gives. Each call reads the files it needs again, so a rebuilt registry shows at the next call.
- Each tool takes an optional `framework`, `leptos` or `dioxus`. Without it, a call takes `--flavour`, then the framework the project's `Cargo.toml` names, found as for the other commands. Claude Code gives the project's folder in `CLAUDE_PROJECT_DIR`, and when it is set the search for `Cargo.toml` starts there. Outside a project, or in one that names both frameworks, a call without `framework` is refused with a message that asks for it.
- An item's kind comes from its first category, as on the site: `primitives`, `components`, `blocks`, `templates` and `motion` give the five kinds, and any other category gives `lib`. Its category is its first one for `lib`, and its second one otherwise.
- `search_items` ranks with the scorer of the site's search (`search-score.ts`): the same weights per field and the same accent folding, with ties going to the shorter title in UTF-16 units, then to the registry's order. On the 1,216 items of ndekoui's registry, it returns what the site's own scorer returns, in the same order.
- `get_item` sends what the item is and needs, its page on ui.ndekocode.dev and the command that installs it, then the source of its files. Past 60,000 characters of source, counted in UTF-16 units as the hosted server counts them, it lists the remaining files, and `file` reads one of them. An item it needs is named by its registry name when the public registry serves it in the same flavour, and by its address otherwise.
- `get_install_command` answers `cargo ndekoui add <names>`. It adds `--flavour` when the project's `Cargo.toml` does not name that framework, and `--registry` when the server reads another registry than the public one, a folder as its full path. A word that a POSIX shell would read differently is single-quoted.
- `get_theme` reads the theme item's stylesheet: the tokens of `:root` and `.dark`, leaving out a `:root` inside a media query, the variables of the `@theme` blocks, the top-level `@utility` names and every `@keyframes` name. Its answer equals the hosted summary of ndekoui's `theme.json` at the commit in `parity.json`.
- `mcp init --client <editor>` adds the server, as `ndeko-ui-rs`, to the file the editor reads in the project's folder, the folder of its `Cargo.toml`: `.mcp.json` for Claude Code and for VS Code, `.cursor/mcp.json` for Cursor, and `.codex/config.toml` for Codex. Its entry runs `cargo ndekoui mcp`, with `--flavour` when `Cargo.toml` alone does not settle the framework, and `--registry` when the registry is not the public one, a folder as its full path.
- Where each editor starts the server: Claude Code sets `CLAUDE_PROJECT_DIR`, which the server reads. Cursor does not say, so its entry passes `--manifest-path ${workspaceFolder}/Cargo.toml`, a variable Cursor fills with the folder it opened. VS Code and Codex do not say either for these files, and their entries carry no path, so that the file can be committed; a server started outside the project asks each call for its `framework`.
- VS Code's documentation points new Copilot setups to `.mcp.json` at the workspace root, the file Claude Code reads too. It calls `.vscode/mcp.json`, which ndekoui's `/mcp` guide still shows, the format of its Local harness, which is deprecated and goes away in February 2027. Codex reads `.codex/config.toml` in trusted projects only, and `mcp init` leaves the user's own Codex settings alone.
- The other servers and settings stay, in their order. A JSON file keeps its indent and line endings. toml_edit keeps the rest of a TOML file, comments included, and the new table lands beside the other servers. An entry that differs is kept unless `--overwrite` is given, and `--dry-run` writes nothing. A file that cannot take the entry (not JSON or TOML, not an object, an inline `mcp_servers`) is refused with the entry to add by hand, and the file passes the link checks of `add`.
- What differs from the hosted server: `list_categories` and `get_design_guidelines` are not served, and the server is shaped so they can join without a change elsewhere. The hosted `list_items` also matches a component by its family (`forms`, `data-display`), which is site data the registry does not carry, so here `category` takes a category only. A motion item sits in its registry category and has no `previewUrl`, since the registry does not name the site's motion docs pages.

## One site

- ui.ndekocode.dev stays the only home, and its look does not change.
- Each item page gains a framework switch (React, Leptos, Dioxus) for the code and the install command, built from the tabs or the segmented control the site already has.
- A Rust preview shows the Rust build itself: the static Leptos and Dioxus galleries appear in the site's preview frame.

## Starters

`starters/leptos-csr`, `starters/leptos-ssr` (cargo-leptos with Axum), `starters/leptos-tauri` and `starters/dioxus` (web, desktop and mobile). Each is built and checked whenever the workspace changes version.

- Each starter is a project of its own, with its own `Cargo.lock`: the workspace excludes `starters/`.
- A starter shows one page, with a heading and the command that adds an item. It has no router: an app adds one when it needs pages.
- Every starter has the same Tailwind input: Tailwind, `./ndeko.css`, `@custom-variant dark (&:is(.dark *))`, the system UI font stack of ndekoui's site, and its base styles (`border-border outline-ring/50` on every element, `bg-background text-foreground` on the body). It sits where the build tool looks: `style/main.css` for the Leptos starters, `tailwind.css` at the root for Dioxus.
- `ndeko.css` beside it is a copy of `registry/theme/ndeko.css` that `cargo xtask sync-theme` writes. Its `--check` reports a copy that differs.
- A script follows the system's light or dark setting, as ndekoui's site does. It sets the `dark` class and `color-scheme` on `<html>`, and again when the setting changes. The Leptos starters run it in the head, before the page shows. The Dioxus starter adds it with `document::Script`, the same way on every platform.
- `leptos-csr` is built by Trunk, with Tailwind pinned in `Trunk.toml`. Trunk picks its wasm-bindgen CLI from the lockfile.
- `leptos-ssr` is built by cargo-leptos 0.3.12, which carries wasm-bindgen 0.2.130 inside, so the starter pins `wasm-bindgen = "=0.2.130"`. Leptos's Axum layer serves the app at `/` when there is no router.
- cargo-leptos passes Tailwind's output through a second CSS step for the browsers `browserquery` names. `leptos-ssr` names the ones Tailwind 4 supports (Chrome and Edge 111, Firefox 128, Safari 16.4), so the step adds no fallback for older browsers. Its stylesheet then holds the same variables, classes and layer order as Trunk's.
- `leptos-tauri` is a Trunk page like `leptos-csr` inside a Tauri 2.12 app (`src-tauri`, from Tauri's own `cargo tauri init`, cut down to the window). The page and the app share one workspace and lockfile, and need Rust 1.90. Trunk serves the page on port 1420, which `devUrl` names. `beforeBuildCommand` is `trunk build --release` (Tauri's scaffold writes `trunk build`), so an app build ships an optimised page. Tauri runs it for `cargo tauri build --debug` too: the `app bundle` check of `parity.json` passes `--config` to run `trunk build` instead. The app icons come from the ndekoui mark through `cargo tauri icon`. `security.csp` is unset, as in Tauri's own template, until the window can be checked.
- `dioxus` follows dx's own layout: a feature per platform (`web`, `desktop`, `mobile`), `tailwind.css` at the root, and an empty `assets/tailwind.css` that dx fills on each build, so the app compiles before the first one.

## Galleries

`gallery/leptos` is a Trunk app of the workspace, built for the web like `leptos-csr`. It shows each item as ndekoui's site does, so the side-by-side check compares like with like.

- `/view/kit/<name>` is a primitive's own page, the port of ndekoui's item presentation: the mark and the library's name, the item's title, a link back to its catalogue tile and the theme switch above; the item centred on its stage; its name and its install command below.
- `/` and `/kit` show the catalogue, the port of ndekoui's Primitives page: the count, the title and its line, then each group in its section, with a tile per primitive the registry has. A tile holds the primitive's title, its name, the icon that opens its own page in a new tab, and its demo on a stage, and spans the columns its kind needs, as on the site. A group joins `src/kit.rs` with its first ported primitive.
- Every other address shows ndekoui's not-found page. The catalogue and the not-found page sit in the site's frame, under a bar that keeps both ends of ndekoui's header: the mark and the name, and the theme switch. The bar sticks to the top and takes its tint once the page scrolls. The header's sections lead to pages the gallery does not have, its search and its phone menu are built on primitives still to port, and its GitHub link waits for the repository.
- The gallery reads the address in the browser, so a static host serves `index.html` at every address. The browser's own jump to `/kit#<name>` happens before the tiles exist, so the catalogue makes it once they do.
- Four parts of ndekoui's catalogue wait for their primitives, and come with them: the tile's Code dialog (Dialog), the page's theme tabs (Tabs), the tooltip of the full-page icon (Tooltip) and the stage's `ClockGate`, which stops live clocks off screen (live duration). Until the Code dialog exists, the page's line stops before inviting people to open the code.
- The items are the registry's own files, included at the paths where `cargo ndekoui add` writes them (`src/components/ui/button.rs`), so the gallery runs the code a project gets.
- `build.rs` reads each item's name and title from `dist/r/rs/leptos/index.json`, so the gallery never retypes them. `src/kit.rs` lists each primitive's demo and the room its preview takes. A demo is ndekoui's, row for row.
- The stylesheet is the starters' input, with `@source "../../../registry/leptos"`, the keyframes of the theme switch's icon, ndekoui's rule that pauses animations off screen, and its view transition rules.
- The theme behaves as next-themes does on ndekoui's site. A script in the head puts the stored choice, or else the system's setting, on `<html>` before the page shows. The page then follows the system's setting while no choice is stored, and a choice made in another tab. Transitions stop while the class changes.
- The theme switch opens light in a circle from the button and closes dark back into it. It reaches the view transition API through `js_sys::Reflect` (`src/site/reflect.rs`), since web-sys keeps that API behind its unstable APIs.
- The install command is `cargo ndekoui add <name>`. Cargo is the only package manager of a Rust project, so ndekoui's menu that picks one has no counterpart.
- Off screen, a stage holds the loops of its item, as ndekoui's does. Once it is more than 100px beyond the window, it carries `data-offscreen`, and the stylesheet pauses the CSS animations inside it. The endless animations started from script in it are paused, then played again when it comes back. They are reached through the Web Animations API, by `js_sys::Reflect` as well.
- ndekoui shows its replay button only on the page of a docs example, never on a primitive's page, so the gallery's pages have none.

`gallery/dioxus` is the same gallery for Dioxus, built for the web. It has the same pages as the Leptos gallery: the catalogue at `/` and `/kit`, each primitive's own page, and the not-found page in the site's frame. They have the same classes, demos and behaviour, and the four parts of ndekoui's catalogue that wait for their primitives wait here too.

- Decision 7 holds throughout: no Rust code of the gallery reaches the page through web-sys, so the same code runs where Dioxus runs Rust outside the webview.
  - The stage and its content report their sizes through `onresize`. The theme switch reads its centre through `onmounted` and `get_client_rect`.
  - The rest goes through short scripts run with `document::eval`. `src/site/page_events.rs` runs one for as long as a component lives and hands Rust each value it sends: the bar's scroll, the theme and the stage's watch off screen use it.
  - `src/site/theme.js` reads, stores and changes the theme, follows the system and the other tabs, and plays the circle.
  - One-off scripts measure the stage's anchor a frame after it centres its item, write to the clipboard, keep time (`src/site/page_timer.rs`), and bring the tile the address names into view.
- Inside the circle's view transition, the theme script waits for the page's next timer, so Dioxus has drawn the new icon before the browser captures the new page, as `flushSync` makes sure on the site.
- The theme switch's two icons are drawn alike, so each is keyed by its theme. Without the key, Dioxus would keep the old element and the new icon would turn only once.
- The address comes from Dioxus's history (`history().current_route()`), which leaves out the folder a build serves the gallery from. The gallery cuts the query and the fragment. Each link loads its page, so the gallery needs no router. The catalogue takes the fragment from the same history, as the name of the tile to bring into view, since that history holds the address wherever the gallery runs.
- dioxus-web 0.7.10 reads `window.location` for that history, but asks web-sys for `Location` only along with its development tools, which would keep reconnecting to dx's server. The gallery turns that feature on itself.
- dx 0.7.10 needs esbuild on `PATH` (see Tailwind), which this machine does not have yet. Until then the gallery is built by hand: `cargo build --target wasm32-unknown-unknown`, `wasm-bindgen --target web` at the lockfile's version, and Tailwind 4.3.4 on `tailwind.css`, with a copy of `index.html` that loads the generated module. The page links its stylesheet and its icon itself, since an `asset!` path resolves only in a build that dx makes.
- Off screen, a stage holds its loops as in the Leptos gallery. Dioxus's `onvisible` shares one observer that takes no margin, so each stage has a page script of its own (`src/site/offscreen_pause.rs`). The script watches the stage with ndekoui's 100px margin, sends whether it is on screen, and pauses and plays the stage's scripted loops itself. It finds the stage by an id the stage takes from it.
- A component's props need `PartialEq`, so a catalogue unit and a group compare by their name, and a registry item derives it. A unit holds its demo as a function.
- The full-page icon is a link drawn as a button. `target` and `rel` are not global attributes, so they reach the anchor as custom attributes, through the list of attributes the button passes on.
- `build.rs` reads each item's name and title from `dist/r/rs/dioxus/index.json`. The stylesheet is the Leptos gallery's, rule for rule, with `@source "../../registry/dioxus"`.

## Checks

An item is finished only when every check passes, and `parity.json` records each one:

- **lint**: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` for the host, and `cargo clippy --workspace --exclude xtask --exclude cargo-ndekoui --target wasm32-unknown-unknown -- -D warnings`, since `xtask` and `cargo-ndekoui` only run on the developer's machine;
- **unit tests**: `crates/core` has a test for every state machine and keyboard map;
- **builds**: both galleries; each Dioxus item also for desktop with `dx build`; the Leptos Tauri starter once per phase;
- **side by side**: the React full page on ui.ndekocode.dev and the Rust full page of each flavour, at 1440px and 375px, light and dark, at rest and with every layer open; any visible difference is a defect, except font rendering by another engine;
- **motion**: the same frames at the same moments, the same direction and easing, durations within 20ms, nothing that jumps, and with reduced motion the movement drops while the fades stay;
- **engines**: Chromium and WebKit, since Tauri and Dioxus show the app with WebKit on macOS and Linux and with WebView2 on Windows;
- **keyboard**: the same keys do the same things as on the React item, focus is visible and never lost, and an axe-core pass shows no new violation;
- **at rest**: once settled, nothing runs unless the React item runs it too;
- **worst case**: where the item shows data, long names, the empty state and many items.

## Parity record

`parity.json` holds:

- `upstream`: the ndekoui repository and the commit the port follows;
- `theme`: the ndekoui commit `registry/theme/` was generated from, and two checks: `same as ndekoui` (each file compared with ndekoui's, with other tools than the task that wrote it) and `tailwind compiles it` (Tailwind 4.3.4 builds the theme with every preset and a Rust file that uses its classes);
- `icons`: the ndekoui commit and the Hugeicons version the icons were generated from, and one check: `same as ndekoui` (each icon of each flavour compared with ndekoui's React icon as React renders it, with another tool than the task that wrote it);
- `merge`: the ndekoui commit and the tailwind-merge version the class groups were generated from, their number, and three checks: `lint`, `same as ndekoui's cn` (ndekoui's own `cn`, run in Node with the tailwind-merge and clsx tarballs of its lock, and the Rust `cn` get the same inputs: every class string and static `cn(...)` call of the catalogue, conflicting classes with variants, `!` and postfixes, and classes made from every group; the answers must be equal, and so must the 25 validators on a corpus of values and the class groups themselves) and `unit tests`;
- `starters`: for each starter, the ndekoui commit its theme copy comes from, and its checks: `lint` (format, and clippy for each target and feature it builds), `debug build` (its build tool in debug; Cargo's own builds for Dioxus), and where they apply `server sends the page` (the server's HTML, stylesheet and browser code fetched without a browser), `app bundle` (`cargo tauri build --debug`) and `dx build` (dx's web and desktop builds);
- `galleries`: for each gallery, the ndekoui commit its pages follow, and its checks: `lint` (format, and clippy for wasm32 and the host), `debug build` (in debug and without a warning, by Trunk for Leptos, and by Cargo, wasm-bindgen and Tailwind for Dioxus until dx can run; its stylesheet holds a rule for every class Tailwind finds in the gallery's files and the registry items it shows, read alone), `dx build` (for Dioxus, dx's web and desktop builds), `side by side` (each page of the gallery beside ndekoui's, at 1440px and 375px, light and dark) and `motion` (the theme switch, its icon and the copy button, beside ndekoui's);
- `registry`: the checks of the registry build: `lint`, `matches the architecture` (every file of `dist/r/rs` and `dist/dx` read with other tools than the task: the fields and their order, ndekoui's values, each file's content, SHA-256 and target, each index entry against its item, dx's manifest fields, and no extra file), `dx adds the theme` (dx 0.7.10, in a copy of the Dioxus starter, lists the tree and adds `theme` from it: the folder without its manifest and the `pub mod` line; Tailwind 4.3.4 then builds the same stylesheet as the starter's, byte for byte, and Cargo checks the app for the web) and `dx adds an item with its needs` (dx takes the needed components and crates from this repository at its tag, so it waits for the repository to be published);
- `cli`: the checks of `cargo ndekoui`: `lint`, `debug build`, `adds the theme to each starter` (in a copy of each starter, the theme is found up to date, then a preset is created and its import written right after the theme's, a second run changes nothing, and Tailwind 4.3.4 compiles the input with the preset's colours last; a changed file is kept, `--overwrite` replaces it, and `--dry-run` writes nothing), `puts a new preset last` (a preset imported earlier stays before the new one, from any folder, and the project's own import after the theme stays after it; two presets in one command keep their order; an input without the theme gains its lines, and a missing Dioxus input is created; `add` names the presets when the input imports more than one, each once), `sets each starter up` (in a copy of each starter, `init` finds the input its build tool reads and the theme up to date; with the theme file and its lines removed, it writes them back the same; a new input named for cargo-leptos or dx is created, and Tailwind 4.3.4 compiles it with `dark:` following the `dark` class; `--dry-run` writes nothing; a changed theme is kept, then replaced with `--overwrite`), `reads a registry address` (a copy of `dist/r/rs` served on this machine: `list`, `add` and `init` read it, a missing item or index is reported, and a changed file is refused; a plain http address of another machine is refused), `refuses each planted mistake` (each in its own copy, with nothing written: a target outside the project, absolute or hidden, a link out of the project or to nowhere, a wrong SHA-256, an item or a needed item of another flavour or another registry, two items writing one target, a renamed item, a file that is neither a theme file nor a Rust file under `src/`; for `init` and `add`, an input outside the project, hidden, through a link out of the project or to nowhere, a theme file, a file without Tailwind's import, and a setting that is not a string), `serves the registry over MCP` (the debug binary driven over stdio in copies of the starters: the handshake and each tool's schema; `list_items` paging, categories and refusals; `search_items` against the site's own scorer on the 1,216 items of ndekoui's registry; `get_install_command` run in the project it was built for, and shell quoting; `get_item` on planted items for the source budget, the `file` argument and the page addresses; `get_theme` against the hosted summary of ndekoui's `theme.json`, and a stylesheet with comments, strings and escapes; the framework of a call inside and outside a project, and from the folder Claude Code names), `writes each editor's MCP setting` (in copies of the starters, for each editor: the file is created, a second run changes nothing, and a merge keeps the other servers, the order, the indent, the line endings and the comments; a changed entry is kept, then replaced with `--overwrite`; `--dry-run` writes nothing; broken files and links out of the project are refused with nothing written; `--flavour` and `--registry` join the entry only when needed; and the command each file names, started through Cargo as the editor starts it, reaches a server that finds the project's framework), `merges the crates an item needs` (in copies of the starters, with presets that need crates: the entry goes last in an unsorted table and in alphabetical order in a sorted one, a comment on the next entry stays with it, the Tauri workspace manifest and a CRLF manifest keep their layout, and a second run finds the entry the same; an entry by path or renamed with `package` is kept with a note; the features of two items are merged; a missing `[dependencies]` is created; eight wrong needs are refused with nothing written), `declares each Rust file as a module` (in copies of the starters, with presets that bring Rust files: `mod components;` in `src/main.rs`, `pub mod components;` in `src/lib.rs`, new `mod.rs` files, the `components.rs` layout, alphabetical order in the first run of `mod` lines, a run under `#[cfg(test)]` left alone, CRLF and a file without a final newline kept, and a second run changes nothing; ten refusals with nothing written, among them both files of one module, an inline module, names that cannot name a module, an item that writes a module file, no crate root and a link out of the project), `adds the button to each starter` (in a copy of each starter, `add button` writes the button, the git entry of the flavour crate and three `mod` lines, `--dry-run` writes nothing, and a second run changes nothing; a changed button is kept, then replaced with `--overwrite`; `add utils` adds the crate to a project without a Tailwind input; `init` refuses a theme that needs a code item), `builds each starter with the button` (the git entry turned into a path to this repository, in a target folder of their own: debug builds of `leptos-csr` and the `leptos-tauri` page for wasm32, of `leptos-ssr` with `ssr` and of its library with `hydrate` for wasm32, and of `dioxus` for wasm32 with `web` and for the host with `desktop`; a page that uses the button builds without a warning) and `builds each starter with its own tool` (the same copies, with three buttons in each page: `trunk build` for `leptos-csr` and the `leptos-tauri` page, `cargo leptos build` for `leptos-ssr`, Tailwind 4.3.4 on the Dioxus input and `cargo tauri build --debug` for the app, each without a warning; each stylesheet holds a rule for every class Tailwind finds in the button and the page read alone; the `leptos-ssr` server sends the page, its buttons byte for byte the markup `same as ndekoui` compared with React, and the stylesheet and browser code as built);
- `items`: one row per registry name, with the ndekoui commit the port read (`commit`), the state of each flavour (`leptos` and `dioxus`: `done` once every check passes, `gap` or `todo`), and `checks`, which gives each check above `passed`, `failed`, `not run` or `n/a`, with the date of the run. An item also has `same as ndekoui`: the markup each flavour renders on the server is compared with what React renders for the item, over its props and states, and the classes it exports with the React ones.

## Free, under MIT

- There is no paid tier and no locked item.
- `LICENSE` keeps ndekoui's copyright lines. `THIRD_PARTY_NOTICES.md` carries the notices of the ndekoui parts this repository ports, and of the packages its icons, its class merge and its motion math come from.
- No code is copied from another Rust UI library.
