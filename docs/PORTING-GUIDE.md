# Porting guide: ndekoui items into Leptos and Dioxus

This guide is the brief for anyone, person or agent, who ports an ndekoui item to ndekoui-rs. Read it completely before writing a file. [ARCHITECTURE.md](ARCHITECTURE.md) says why the project is built this way. This guide says how to write each file.

An item lands in both flavours in the same commit, with the same name, the same props, the same classes and the same motion as the React item.

The Rust blocks of this guide pass `cargo fmt --check` and `cargo clippy -D warnings`, for the host and for `wasm32-unknown-unknown`, with Leptos 0.8.23 and Dioxus 0.7.10. Each block names its file in its fence (` ```rust leptos src/components/ui/badge.rs `), so a script can rebuild the two crates and check them again. They build against this repository's flavour crates, `cn` included.

## Before you start

1. Read the React item at the ndekoui commit `parity.json` follows, with `git -C ndekoui show <sha>:<path>`:
   - its files under `registry/ndeko/<kind>/` and its entry in `registry.json`;
   - the primitives, hooks and helpers it imports;
   - its demo.
2. Open its page and its full page on a local server of ndekoui's site build (`next start` in a copy of the build, at `http://127.0.0.1:<port>`), and play every interaction. That page is the reference for the look and the motion. Never load ui.ndekocode.dev: it is the production site, on a host plan with a monthly request cap.
3. When a piece it needs is missing in ndekoui-rs (a primitive, a hook, a motion recipe, a helper), port that piece first, as its own unit.

## Files and names

| React | Rust |
| --- | --- |
| `registry/ndeko/ui/badge.tsx` | `registry/leptos/ui/badge.rs` and `registry/dioxus/ui/badge.rs` |
| `registry/ndeko/components/button/button-01.tsx` | `registry/<flavour>/components/button/button_01.rs` |
| registry name `button-01` | the same name, `button-01`; the `dx` format spells it `button_01` |
| installed at `components/ui/badge.tsx` | installed at `src/components/ui/badge.rs` |
| `registry/ndeko/lib/motion-presets.ts`, installed at `lib/motion-presets.ts` | `registry/<flavour>/lib/motion_presets.rs`, installed at `src/components/lib/motion_presets.rs` |
| `registry/ndeko/hooks/use-timeouts.ts`, installed at `hooks/use-timeouts.ts` | `registry/<flavour>/hooks/use_timeouts.rs`, installed at `src/components/hooks/use_timeouts.rs` |
| `components/core/word-roll.tsx`, installed at `components/core/word-roll.tsx` | `registry/<flavour>/core/word_roll.rs`, installed at `src/components/core/word_roll.rs` |
| component `Badge` | `Badge` |
| prop `swapKey` | `swap_key` |
| prop `className` | `class` |
| prop `contentClassName` | `content_class`: a `xClassName` prop becomes `x_class` |
| prop `as`, a Rust keyword | `r#as`, as `type` is `r#type` |
| export `badgeVariants` | `badge_variants` |
| the values of `variant` on `Badge` | the enum `BadgeVariant` |
| the values of `as` on `AnimatedSize` (`'div' \| 'span'`) | the enum `AnimatedSizeAs` |
| variant value `'icon-sm'` | `ButtonSize::IconSm` |

- Keep every export of the React file, under its Rust name.
- Helpers and headless parts come from the flavour crate: `ndekoui_leptos` or `ndekoui_dioxus`, never `ndekoui_core` directly.
- Another item comes from its installed path, such as `crate::components::ui::button`, `crate::components::lib::motion_presets` or `crate::components::core::word_roll`. `cargo ndekoui add` rewrites these paths when a project keeps its components elsewhere.
- Keep the demo content of the React demo.

Comments:

- The code carries no comment that repeats it: a clear name says it. `python3 -I tools/strip_comments.py <file or folder>` removes them.
- What the code cannot say, such as a browser's quirk, is a `// NOTE:` of one or two lines.
- The doc comments of the CLI's options and of the MCP server's arguments stay: people and AI editors read them as text.
- The projects a file draws on are named in `THIRD_PARTY_NOTICES.md`, never in the code.

## React to Leptos 0.8

Over the catalogue at 02233b0, the patterns to map most often are `useState` (2,495 uses), `cn` (2,292), `usePrefersReducedMotion` (1,599), `motion` elements (1,146), `useId` (1,046), `useRef` (1,043), `useEffect` (770), `AnimatePresence` (760) and the `render` prop (364).

| React | Leptos 0.8 |
| --- | --- |
| `function Badge(props)` | `#[component] pub fn Badge(...) -> impl IntoView` |
| a prop with a default (`variant`) | `#[prop(into, optional)] variant: Signal<BadgeVariant>`, defaulting to `BadgeVariant::default()` |
| an optional prop with no default | `#[prop(into, optional)] name: MaybeProp<T>` |
| `className` | `#[prop(into, optional)] class: MaybeProp<String>`, merged with `cn` |
| `children` | `children: Children`, or `ChildrenFn` when the content can mount more than once, as inside `<Show>` |
| `...props` on the root element | nothing to declare: the caller adds attributes with `attr:` (`attr:role="status"`), and Leptos puts them on the root element |
| `...props` on an inner element, as `AnimatedSize` spreads them on its content | the root element too: `AttributeInterceptor` would move them, but it builds the children again when the caller adds attributes |
| a callback prop (`onOpenChange`) | `#[prop(into, optional)] on_open_change: Option<Callback<bool>>`, called with `.run(value)` |
| `useState` | `RwSignal::new(value)` |
| a derived value, `useMemo` | a closure, `Signal::derive`, or `Memo::new` when the work is costly |
| `useCallback` | a plain `move` closure |
| `useEffect` | `Effect::new(move \|_\| ...)`: it runs in the browser only, after mount, and again when a signal it read changes |
| an effect cleanup | `on_cleanup(...)`, called inside the effect for a cleanup on each run |
| `useLayoutEffect` | `Effect::new` too; the motion check shows any frame drawn before it runs |
| `useRef` on an element | `NodeRef::<html::Div>::new()`, with `node_ref=` on the element |
| `useRef` holding a value | `StoredValue::new(value)` |
| `createContext`, `useContext` | `provide_context(value)`, `expect_context::<T>()`; `use_context` returns an `Option` |
| `{open && <Panel />}` | `<Show when=move \|\| open.get()>` |
| `items.map(...)` | `.map(...)` and then `collect_view()`; `<For>` with `each` and `key` for a list that changes |
| `data-slot`, `aria-*`, `data-*` | the same attributes: `data-slot="badge"`, `aria-expanded=move \|\| open.get().to_string()` |
| `onClick` on an element | `on:click=move \|_\| ...` |
| a window listener in an effect | `window_event_listener(...)`, removed in `on_cleanup` |
| `setTimeout`, `useTimeouts` | `use_timeouts` (port of the hook, phase 3), on `set_timeout_with_handle` |
| `requestAnimationFrame` | the motion module (phase 2), on `request_animation_frame_with_handle` |
| `ResizeObserver` reading an element's border box | `use_measured_size()` from `ndekoui_leptos::motion`: `node_ref=content.node()` on the element, then `content.size()` |
| `navigator.clipboard` | a helper in `ndekoui_leptos` on web-sys, written with the first item that needs it |
| `useId` | `use_id()` from `ndekoui_leptos`, with the same ids on the server and in the browser; a part that takes an `id` prop uses the caller's first |
| `usePrefersReducedMotion` | `use_prefers_reduced_motion()` from `ndekoui_leptos`, a `Signal<bool>`: `false` while the page is first drawn, then the system's setting |
| Base UI parts | the headless parts of `ndekoui_leptos` |
| `motion` elements, `AnimatePresence`, `layout`, `layoutId` | see "Motion" |
| icons (`<CheckIcon className='size-3.5' />`) | the same names from `ndekoui_leptos::icons`: `<CheckIcon class="size-3.5" />`; `strokeWidth={2.5}` becomes `stroke_width=2.5` and `size={16}` becomes `size=16.0`; other attributes go through `attr:`, such as `attr:style` |
| an icon kept in a list (`icon: Icon`) | `icon: Icon`, drawn with `icon(IconProps::builder().class("size-4").build())` |

## React to Dioxus 0.7

| React | Dioxus 0.7 |
| --- | --- |
| `function Badge(props)` | `#[component] pub fn Badge(...) -> Element` |
| a prop with a default (`variant`) | `#[props(default)] variant: BadgeVariant` |
| an optional prop with no default | `name: Option<T>` |
| `className` | `#[props(into)] class: Option<String>`, merged with `cn` |
| `children` | `children: Element` |
| `...props` | `#[props(extends = GlobalAttributes)] attributes: Vec<Attribute>`, then `..attributes` on the element React spreads them on: the root element, or an inner one, as `AnimatedSize`'s content |
| a callback prop (`onOpenChange`) | `on_open_change: Option<EventHandler<bool>>`, called with `.call(value)` |
| `useState` | `use_signal(\|\| value)` |
| a derived value, `useMemo` | a plain `let`, since the body runs again on each render as in React; `use_memo` when the work is costly |
| `useCallback` | a plain `move` closure |
| `useEffect` | `use_effect(move \|\| ...)`: it runs after the render, never on the server, and again when a signal it read changes |
| an effect cleanup | `use_drop(...)` |
| `useLayoutEffect` | `use_effect` too; the motion check shows any frame drawn before it runs |
| `useRef` on an element | `onmounted`, whose `MountedData` measures, scrolls and focuses on web, desktop and mobile |
| `useRef` holding a value | `use_hook(\|\| Rc::new(RefCell::new(value)))` |
| `createContext`, `useContext` | `use_context_provider(\|\| value)`, `use_context::<T>()`; `try_use_context` returns an `Option` |
| `{open && <Panel />}` | `if open { Panel {} }` inside `rsx!` |
| `items.map(...)` | `for item in items { Item { key: "{item.id}" } }` inside `rsx!` |
| `data-slot`, `aria-*`, `data-*` | the same attributes: `"data-slot": "badge"`, `aria_expanded: "{is_open}"` |
| `onClick` on an element | `onclick: move \|_\| ...` |
| a window listener in an effect | a helper in `ndekoui_dioxus` on `document::eval`, written with the first item that needs it: desktop and mobile have no `window` on the Rust side |
| `setTimeout`, `useTimeouts` | `use_timeouts` (port of the hook, phase 3), on a sleep that works on web, desktop and mobile |
| `requestAnimationFrame` | the motion module (phase 2) |
| `ResizeObserver` reading an element's border box | `use_measured_size()` from `ndekoui_dioxus::motion`: `onresize: move \|event\| content.measure(event)` on the element, then `content.size()` |
| `navigator.clipboard` | a helper in `ndekoui_dioxus` on `document::eval`, written with the first item that needs it |
| `useId` | `use_id()` from `ndekoui_dioxus`, with the same ids on the server and in the browser; a part that takes an `id` prop uses the caller's first |
| `usePrefersReducedMotion` | `use_prefers_reduced_motion()` from `ndekoui_dioxus`, a `ReadSignal<bool>`: `false` while the app is first drawn, then the system's setting, read with `document::eval` |
| Base UI parts | the headless parts of `ndekoui_dioxus` |
| `motion` elements, `AnimatePresence`, `layout`, `layoutId` | see "Motion" |
| icons (`<CheckIcon className='size-3.5' />`) | the same names from `ndekoui_dioxus::icons`: `CheckIcon { class: "size-3.5" }`; `strokeWidth={2.5}` becomes `stroke_width: 2.5` and `size={16}` becomes `size: 16.0`; other attributes stay as they are, such as `style` |
| an icon kept in a list (`icon: Icon`) | `icon: Icon`, drawn with `icon(IconProps { class: Some("size-4".to_string()), ..Default::default() })` |

## Classes

- Copy the class strings of the React file byte for byte, and keep each one whole. Tailwind reads the `.rs` files, so a class assembled from pieces with `format!` never reaches the CSS.
- A `cva` call becomes:
  - a `const` for the base classes;
  - one enum per variant prop, whose `match` returns a whole class string, with `#[default]` on the value of `defaultVariants`;
  - `#[allow(dead_code, reason = "an app uses only some of the variants")]` on each of these enums (`sizes` for a size prop): an app built as a binary uses some values, and Rust would warn about the others for good;
  - a `<name>_variants` function that joins the base and the variants with a space, as `cva` does, without merging.
- `cn(&[...])` merges like ndekoui's `cn`: a later class replaces an earlier one of the same group, hairline groups included. It comes from the flavour crate: `ndekoui_leptos::cn` or `ndekoui_dioxus::cn`.
- A conditional class gets a named condition and a named function that returns the whole string, or `""` when nothing applies.
- No one-line `if ... else` expression: it is the ternary operator ndekoui forbids, and rustfmt keeps the short ones on one line. Write a named function, a `match`, or an `if` with an early `return`.
- One operation per line, with a named variable for each step of a dense expression and a name for each part of a compound condition.

## Props, children and attributes

- A prop keeps its React name in snake_case. `className` becomes `class`, the name both frameworks give the attribute.
- In Leptos, a prop that React could change on a later render takes a `Signal<T>` or a `MaybeProp<T>` with `#[prop(into)]`, so a caller can pass a plain value or a signal. The view reads it inside a closure.
- In Dioxus, props are plain values: Dioxus runs the component again when they change, as React does.
- Attributes the caller adds land on the root element, as with `...props` in React: Leptos does it on its own, Dioxus through `extends = GlobalAttributes`.
- When React spreads them on an inner element, Dioxus spreads them there too, and Leptos keeps them on the root.
- A part that React gives a callback (`onOpenChange`, `onValueChange`) takes the same callback, with the same argument.
- A field's value follows Base UI's `Input`: `value` when the caller holds it, `default_value` for the value it starts with, and `on_value_change` with each new value.
- In Leptos, an attribute named after a Rust keyword goes through `attr:` with a raw name: `<Input attr:r#type="email" />`.
- In Dioxus, a starting value goes through `value`, read once with `use_hook`, or through a `<textarea>`'s text. Never use `initial_value`: `dioxus-ssr` prints it as an attribute React's server markup does not have.
- A prop React types as `'horizontal' | 'vertical'` takes `Orientation` from the flavour crate; `as_str()` gives the attribute value.
- A colour prop that feeds a CSS variable, as `Chip`'s `color` sets `--chip`, takes any CSS colour as a `String` and falls back to React's token.
- A `Button`'s `onClick`, `onMouseDown`, `onPointerDown`, `onKeyDown` and `onKeyUp` become `on_click`, `on_mouse_down`, `on_pointer_down`, `on_key_down` and `on_key_up` in Leptos, and `onclick`, `onmousedown`, `onpointerdown`, `onkeydown` and `onkeyup` in Dioxus. The part runs them, so it skips them while the button is disabled, as Base UI does. A Leptos `on:click` on the button would still run.

## The `render` prop

Base UI parts take `render` to draw another element. The catalogue uses it 364 times in 248 files:

- `Button render={<a href />}` (108 uses): a link drawn as a button. In Rust the button takes `href` and draws the `<a>` itself, with Base UI's behaviour for an element that is not a `<button>` and ndekoui's `role="link"`: `<Button variant=ButtonVariant::Outline href="/docs">` in Leptos, `Button { variant: ButtonVariant::Outline, href: "/docs" }` in Dioxus. `nativeButton={false}` has no Rust form, since `href` sets the element. The other props of the React `<a>` go on the button: `aria-label`, `aria-current` and `download` as attributes (`attr:` in Leptos), a click handler as the button's own.
- A trigger or a close part drawn as a `Button` (`DropdownMenuTrigger`, `PopoverTrigger`, `TooltipTrigger`, `DialogTrigger`, `DialogClose` and others, 178 uses) or as a plain `<button>` (39 uses). Its Rust form is settled with the first overlay at phase 2. The result must match the React DOM: one `<button>` that carries the trigger's ARIA and state attributes and the button's classes.
- A trigger drawn as another part, such as a tooltip on a tab or on a menu trigger (14 uses): settled with the tooltip.
- A description drawn as a `<div>` (8 uses), a part drawn as a `motion` element (7 uses) and a computed `render` (9 uses): settled with their parts.
- A part that takes `render` only to change its element (`Badge render={<a href />}`, 1 use): the Rust part exports its classes (`badge_variants`), and the caller writes its own element with them.

## Behaviour

- Base UI's documented behaviour comes from the headless parts: keyboard maps, focus, dismissal, typeahead, ARIA and positioning. Never write it again inside an item.
- Keep the `data-*` state attributes Base UI sets (`data-open`, `data-popup-open`, `data-disabled`, `data-checked`): the class strings select on them (`data-popup-open:bg-foreground/[0.04]`).
- Put anything that touches the page in an effect. In both frameworks, effects run after mount and never on the server, so the server render and the hydration agree.

## Numbers

- `new Intl.NumberFormat(locale, options)` becomes `NumberFormat::new(locale, &options)`, from `ndekoui_leptos::number_format` or `ndekoui_dioxus::number_format`. Its `format` and `formatToParts` become `format(value)` and `format_to_parts(value)`, and `value.toLocaleString(locale, options)` is `format(value)` on the same format.
- The locale is a `NumberLocale`: `EnUs`, the default of ndekoui's components, `En` or `EnIe`. The options keep Intl's names in snake_case, and a `const` holds the ones React keeps in a module constant: `NumberFormatOptions { style: NumberStyle::Currency(Currency::Usd), maximum_fraction_digits: Some(0), ..NumberFormatOptions::new() }`.
- Options Intl refuses with a `RangeError` give a `NumberFormatError` instead of a format.
- A locale or an option no item uses yet goes into `ndekoui-core` first, with CLDR's data, and is compared with Node's `Intl` as the others were.

## Motion

Micro-interactions are the identity of ndekoui: a port is finished only when it carries every one of the React item, with the timings, easings and springs of section 7 of ndekoui's `docs/DESIGN-SYSTEM.md`.

| React | Rust, in both flavours |
| --- | --- |
| press, hover and focus written as classes (`active:scale-[0.97]`) | the same classes |
| `motion` element with `initial`, `animate` and `exit` inside `AnimatePresence` | the `Presence` part, `use_presence(is_shown, motion)`, which keeps the element until its exit transition ends |
| keyed `motion` rows mapped inside `AnimatePresence initial={false}` | the list part, `use_presence_list(items, key_of, PresenceMode::Sync)`, with `use_row_presence(presence, motion)` in each row's component |
| `AnimatePresence mode='popLayout'` around a keyed child | the `Swap` part, `use_swap(value, key_of)`, a list of one row |
| keyed rows mapped inside `AnimatePresence mode='popLayout'` | the list part with `PresenceMode::PopLayout` |
| `AnimatePresence mode='wait'` around a keyed child | the list part with `PresenceMode::Wait` |
| `AnimatePresence` with `initial` left true around keyed rows | `use_entering_presence_list(items, key_of, mode)` |
| a look whose values are CSS text (`{ transform: 'translateY(110%)', filter: 'blur(4px)' }`) | a `Target` with `css: &[("transform", "translateY(110%)"), ("filter", "blur(4px)")]`, in the look's order |
| `delay` in a presence's `transition`, or in its exit look's | `delay` or `exit_delay` in the `PresenceMotion`, in seconds |
| `layout` on a box whose content changes | `AnimatedSize` |
| a `motion` box with `initial={false}` that moves its `height` or `width` to its content's measured size | `use_measured_size()` on the content and `size_style(axis, size, &transition)` on the box |
| `layoutId` on the indicator drawn in the active choice of a group | the travelling indicator: `use_travel_group()` once per group, then `use_travel(group, transition)` in the indicator's component |
| `MotionNumber`, a word roll | `MotionNumber`, `WordRoll` |
| `drag`, `dragConstraints`, `dragElastic`, `dragMomentum`, `dragSnapToOrigin`, `dragListener` | the drag part, `use_drag(DragOptions { direction, limits, elastic, has_momentum, snaps_to_origin, listens, .. })` |
| `onDragStart`, `onDrag`, `onDragEnd` | `on_start`, `on_drag`, `on_end`, called with the same `PanInfo` |
| `dragControls.start(event)` from a grip or another element | `drag.start(&event)` in that element's `pointerdown` |
| `animate` on the `x` a drag moves, such as a card thrown out | `drag.animate_to(target, transition)` |
| `useTransform` on the dragged `x` or `y` | a style derived from `drag.offset()` |
| `useSpring`, `useMotionValue`, `useTransform` | the spring and value math of the motion module |
| a preset of `lib/motion-presets` (`springOf(shouldReduceMotion)`, `FADE`) | the same preset from `crate::components::lib::motion_presets` (`spring_of(should_reduce_motion)`, `FADE`) |
| `{ duration: 0.2, ease: [0.23, 1, 0.32, 1] }` | `Transition::tween(0.2, CubicBezier::new(0.23, 1.0, 0.32, 1.0))` |
| `{ type: 'spring', duration: 0.3, bounce: 0 }` | `Transition::spring(0.3, 0.0)` |
| `{ duration: 0 }` | `Transition::Instant` |
| `initial`, `animate`, `exit` and `transition` from one preset (`rowPresenceOf(shouldReduceMotion)`) | a `PresenceMotion` (`row_presence_of(should_reduce_motion)`), which the `Presence` part plays |

These parts form the motion module of phase 2.

- CSS first: transitions, `@starting-style`, the theme's keyframes and the `data-*` state attributes carry most motion, cost nothing at rest and retarget when interrupted.
- `use_presence(is_shown, motion)` gives `is_mounted()`, to draw the element under a `Show` in Leptos or an `if` in Dioxus, and `style()`, its inline style. The element also takes `node_ref=presence.node()` in Leptos, and in Dioxus `onmounted: move |event| presence.on_mounted(event)` with `"data-ndekoui-presence": presence.mark()`, the mark by which the presence finds its transitions in the page. Items shown on the first render start at rest, as with `AnimatePresence initial={false}`; ndekoui's other `AnimatePresence` blocks only wrap elements hidden at mount, so the same part serves them. A look with `height: auto` measures `scrollHeight`, which leaves out the border: draw a border on a child of the moving element.
- For a keyed list, `use_presence_list(items, key_of, mode)` gives `rows()`: each row has its `key`, its `item` and a `presence` for the row's component. Draw them with a `For` keyed by `row.key` in Leptos, or a `for` with `key: "{row.key}"` in Dioxus. The row's component calls `use_row_presence(presence, motion)` and draws its element without a `Show` or an `if`: the list keeps a leaving row until it has left. A Leptos `For` draws a key's row once, so an item that changes under the same key needs a signal of its own. `mode` is `PresenceMode::Sync`, motion's default, `PresenceMode::PopLayout` for `mode='popLayout'` or `PresenceMode::Wait` for `mode='wait'`. `use_entering_presence_list(items, key_of, mode)` is the same list when `AnimatePresence` leaves `initial` true: its first rows draw their `initial` look, on the server too, then enter.
- With `PresenceMode::PopLayout`, a leaving row leaves the flow at once, pinned where it stood with `position: absolute`, so the rows after it take its place while it leaves. `use_swap(value, key_of)` is that list for one keyed value, as most `popLayout` blocks swap one icon for another; draw its `rows()` as a list's. The row's element takes `node_ref=presence.node()` in Leptos; in Dioxus it also writes `"data-ndekoui-pop": presence.pop_id()`, so the list finds it in the page. An inline element has no size to pin and stays in the flow, as with motion, which is why ndekoui's swapped spans carry `flex`.
- With `PresenceMode::Wait`, the leaving rows are drawn alone until they have all left, then the items enter. ndekoui waits around one keyed child at a time, and there the list draws what motion draws. With several keys, motion 14.9.1 can keep rows that have left in the page until the items change again, and the list draws its items as soon as its leaving rows have left.
- A look whose values are CSS text gives them in `css`, in its object's order. They are written first, then height, opacity and blur, then the transform the offsets and the scale make, unless `css` gives one. A look that mixes text and numbers in another order gives all its values as text. A `delay` waits before the move, as motion's does, and the step that ends the move counts it.
- motion's `custom`, which hands a row that starts leaving the value of that render for its exit look, needs no part of its own: derive the row's `PresenceMotion` from that value, as a signal in Leptos, and in Dioxus pass it to every row, the leaving ones included. motion 14.9.1 never re-resolves a running exit, so a row that has started leaving keeps its motion when the value changes again, as the word roll's rows do with `next_row_motion`.
- `AnimatedSize` measures its content and moves its own size there, and its parts serve any box that follows its content. `use_measured_size()` reads an element's border box each time it changes. `size_style(axis, content.size(), &transition)` writes the box's inline style: `height:auto;width:auto` until the content is measured, as motion's server render writes it, then the content's size on each side the `SizeAxis` moves, with its transition, and `auto` on the other side, as motion keeps it.
- `WordRoll` (`motion-word-roll`) keeps React's props: `text` or `words`, `labels`, `direction` (`WordRollDirection::Up` or `Down`), `value` (an `f64`), `accessible_text` and `class`. A word is a `WordRollWord`: a text, from a `&str` or a `String`, which rolls as one word, spaces included, or `WordRollWord::node(key, text, view)`. In Leptos the view is a closure that runs once, when its slot draws it, so a node whose content changes under the same key, such as a price, reads its signals inside the closure; in Dioxus it is an `Element`, drawn again with each render. The slot plan lives in `ndekoui-core` (`WordRollState`), and each slot is a waiting list of one row.
- The travelling indicator follows the choice of a group. `use_travel_group()` gives the group's `TravelGroup` once, as `useId()` gives the `layoutId`: pass it to the indicator, for example in the group's context. The component that draws the indicator in the active choice calls `use_travel(group, transition)`, and the choice draws that component under a condition: a `Show` or `move || is_active.get().then(...)` in Leptos, an `if` in Dioxus. Its element takes `node_ref=indicator.node()` in Leptos; in Dioxus it writes `"data-ndekoui-travel": indicator.mark()` and hands its `onmounted` event to `indicator.on_mounted(event)`. A new indicator starts where the group's last one was drawn and travels to its place; the group's first one, and any one with reduced motion, shows at once. motion's `layoutDependency` needs no part of its own: an indicator drawn again in the same place starts from the same box and stays still. Elements that morph into others under one `layoutId`, such as a card that opens into a dialog, come with the components that draw them.
- The drag part follows motion 14.9.1's drag. In Leptos the element takes `node_ref=drag.node()`, and the box of `DragLimits::Inside(area)` takes `node_ref=area.node()`. In Dioxus they take `"data-ndekoui-drag": drag.mark()` and `"data-ndekoui-drag-area": area.mark()`, each with its `onmounted` handed over. The drag writes the element's `translate`, so its other inline styles go through `style:` properties in Leptos or style attributes in Dioxus, never one `style` string, which would wipe it, and no `translate-*` utility goes on the element. A tilt or a scale goes through `rotate` or `scale` in Leptos and through `transform` in Dioxus, which has no `rotate` style attribute: both apply after the `translate`, as motion's transform does. A callback that moves the element sets a signal, and an effect calls `animate_to`, since the drag does not exist yet when its options are written. Dioxus's pointer events carry no target element, so a grip that keeps its press for itself calls `stop_propagation()` in its own `onpointerdown` before `drag.start(&event)`.
- With reduced motion, movement drops and fades stay. Read the preference with `use_prefers_reduced_motion()`, never during the first render.
- A transition plays in CSS through `css_timing()`: its duration, and its timing function, `cubic-bezier()` for a tween or the spring's own `linear()` curve. `css_timing().transition("opacity")` writes one entry of the `transition` property.
- Once the item settles, nothing runs: no animation frame loop and no timer, unless the React item runs one too.

## Worked example: `Badge`

### The React item

`registry/ndeko/ui/badge.tsx` at 02233b0:

```tsx
'use client';

import { mergeProps } from '@base-ui/react/merge-props';
import { useRender } from '@base-ui/react/use-render';
import { cva, type VariantProps } from 'class-variance-authority';

import { cn } from '@/registry/ndeko/lib/utils';

const badgeVariants = cva(
  "inline-flex h-5 w-fit shrink-0 items-center justify-center gap-1 whitespace-nowrap rounded-md px-1.5 text-xs font-medium [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-3",
  {
    variants: {
      variant: {
        default: 'bg-primary/10 text-primary-ink',
        secondary: 'bg-foreground/[0.06] text-foreground',
        outline: 'bg-card text-foreground hairline-ring ring-border',
        success: 'bg-success/10 text-success-foreground',
        warning: 'bg-warning/10 text-warning-foreground',
        info: 'bg-info/10 text-info-foreground',
        destructive: 'bg-destructive/10 text-destructive-ink',
      },
    },
    defaultVariants: {
      variant: 'default',
    },
  }
);

type BadgeProps = useRender.ComponentProps<'span'> &
  VariantProps<typeof badgeVariants>;

function Badge({ className, variant, render, ...props }: BadgeProps) {
  const defaultProps = {
    'data-slot': 'badge',
    className: cn(badgeVariants({ variant }), className),
  };

  return useRender({
    defaultTagName: 'span',
    render,
    props: mergeProps<'span'>(defaultProps, props),
  });
}

export { Badge, badgeVariants, type BadgeProps };
```

What has to cross over:

- the base classes and the seven variants, as whole strings;
- `default` as the default variant;
- `className`, merged after the variant classes;
- `data-slot="badge"` on a `<span>`;
- any other attribute, on the `<span>`;
- the `badgeVariants` export;
- `render`, used once in the catalogue: `badge_variants` covers it.

### Leptos

`registry/leptos/ui/badge.rs`, installed at `src/components/ui/badge.rs`:

```rust leptos src/components/ui/badge.rs
use leptos::prelude::*;
use ndekoui_leptos::cn;

const BADGE_BASE: &str = "inline-flex h-5 w-fit shrink-0 items-center justify-center gap-1 whitespace-nowrap rounded-md px-1.5 text-xs font-medium [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-3";

#[allow(dead_code, reason = "an app uses only some of the variants")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Outline,
    Success,
    Warning,
    Info,
    Destructive,
}

impl BadgeVariant {
    pub fn class(self) -> &'static str {
        match self {
            Self::Default => "bg-primary/10 text-primary-ink",
            Self::Secondary => "bg-foreground/[0.06] text-foreground",
            Self::Outline => "bg-card text-foreground hairline-ring ring-border",
            Self::Success => "bg-success/10 text-success-foreground",
            Self::Warning => "bg-warning/10 text-warning-foreground",
            Self::Info => "bg-info/10 text-info-foreground",
            Self::Destructive => "bg-destructive/10 text-destructive-ink",
        }
    }
}

pub fn badge_variants(variant: BadgeVariant) -> String {
    let parts = [BADGE_BASE, variant.class()];
    parts.join(" ")
}

#[component]
pub fn Badge(
    #[prop(into, optional)] variant: Signal<BadgeVariant>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let variant_classes = badge_variants(variant.get());
        let caller_classes = class.get().unwrap_or_default();
        cn(&[&variant_classes, &caller_classes])
    };

    view! {
        <span data-slot="badge" class=classes>
            {children()}
        </span>
    }
}
```

- `variant` and `class` can be signals, so the badge follows a state that changes, as the React badge does when it renders again.
- The attributes a caller adds with `attr:` reach the `<span>` with no code here.

In use:

```rust leptos src/release_status.rs
use leptos::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant, badge_variants};

const TAGS: [&str; 3] = ["Rust", "Leptos", "Tailwind"];

fn status_variant(is_live: bool) -> BadgeVariant {
    if is_live {
        return BadgeVariant::Success;
    }
    BadgeVariant::Warning
}

fn status_label(is_live: bool) -> &'static str {
    if is_live {
        return "Live";
    }
    "Building"
}

fn tag_badge(tag: &'static str) -> impl IntoView {
    view! { <Badge variant=BadgeVariant::Secondary>{tag}</Badge> }
}

#[component]
pub fn ReleaseStatus() -> impl IntoView {
    let is_live = RwSignal::new(false);
    let variant = Signal::derive(move || status_variant(is_live.get()));
    let label = move || status_label(is_live.get());
    let publish = move |_| is_live.set(true);
    let tags = TAGS.into_iter().map(tag_badge);

    view! {
        <div class="flex flex-wrap items-center gap-2">
            <Badge variant=variant attr:role="status">
                {label}
            </Badge>
            <Badge variant=BadgeVariant::Outline class="rounded-full">
                "Draft"
            </Badge>
            <a href="/changelog" class=badge_variants(BadgeVariant::Info)>
                "Changelog"
            </a>
            {tags.collect_view()}
            <button type="button" on:click=publish>
                "Publish"
            </button>
        </div>
    }
}
```

### Dioxus

`registry/dioxus/ui/badge.rs`, installed at `src/components/ui/badge.rs`:

```rust dioxus src/components/ui/badge.rs
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const BADGE_BASE: &str = "inline-flex h-5 w-fit shrink-0 items-center justify-center gap-1 whitespace-nowrap rounded-md px-1.5 text-xs font-medium [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-3";

#[allow(dead_code, reason = "an app uses only some of the variants")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Outline,
    Success,
    Warning,
    Info,
    Destructive,
}

impl BadgeVariant {
    pub fn class(self) -> &'static str {
        match self {
            Self::Default => "bg-primary/10 text-primary-ink",
            Self::Secondary => "bg-foreground/[0.06] text-foreground",
            Self::Outline => "bg-card text-foreground hairline-ring ring-border",
            Self::Success => "bg-success/10 text-success-foreground",
            Self::Warning => "bg-warning/10 text-warning-foreground",
            Self::Info => "bg-info/10 text-info-foreground",
            Self::Destructive => "bg-destructive/10 text-destructive-ink",
        }
    }
}

pub fn badge_variants(variant: BadgeVariant) -> String {
    let parts = [BADGE_BASE, variant.class()];
    parts.join(" ")
}

#[component]
pub fn Badge(
    #[props(default)] variant: BadgeVariant,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let variant_classes = badge_variants(variant);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[&variant_classes, &caller_classes]);

    rsx! {
        span {
            "data-slot": "badge",
            class: classes,
            ..attributes,
            {children}
        }
    }
}
```

- `class` is a prop of its own, so `cn` merges it; the other attributes go through `attributes`.
- The enum, its strings and `badge_variants` are the same as in Leptos. Only the component differs.

In use:

```rust dioxus src/release_status.rs
use dioxus::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant, badge_variants};

const TAGS: [&str; 3] = ["Rust", "Dioxus", "Tailwind"];

fn status_variant(is_live: bool) -> BadgeVariant {
    if is_live {
        return BadgeVariant::Success;
    }
    BadgeVariant::Warning
}

fn status_label(is_live: bool) -> &'static str {
    if is_live {
        return "Live";
    }
    "Building"
}

#[component]
pub fn ReleaseStatus() -> Element {
    let mut is_live = use_signal(|| false);
    let variant = status_variant(is_live());
    let label = status_label(is_live());
    let changelog_classes = badge_variants(BadgeVariant::Info);

    rsx! {
        div { class: "flex flex-wrap items-center gap-2",
            Badge { variant, role: "status", "{label}" }
            Badge { variant: BadgeVariant::Outline, class: "rounded-full", "Draft" }
            a { href: "/changelog", class: changelog_classes, "Changelog" }
            for tag in TAGS {
                Badge { key: "{tag}", variant: BadgeVariant::Secondary, "{tag}" }
            }
            button { r#type: "button", onclick: move |_| is_live.set(true), "Publish" }
        }
    }
}
```

## The tables in code

The blocks below put the rows of the tables to work in a small disclosure that is not in the catalogue: its state in a context, a callback, an ARIA attribute that follows the state, a panel shown on condition, and a measure taken after mount. The catalogue's `Collapsible` is ported at phase 2, with Base UI's full behaviour.

```rust leptos src/components/disclosure.rs
use leptos::html;
use leptos::prelude::*;

#[derive(Clone, Copy)]
struct DisclosureContext {
    open: RwSignal<bool>,
    on_open_change: Option<Callback<bool>>,
}

fn panel_height_style(height: i32) -> String {
    format!("--panel-height: {height}px")
}

#[component]
pub fn Disclosure(
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    let open = RwSignal::new(false);
    provide_context(DisclosureContext {
        open,
        on_open_change,
    });

    view! { <div data-slot="disclosure">{children()}</div> }
}

#[component]
pub fn DisclosureTrigger(children: Children) -> impl IntoView {
    let context = expect_context::<DisclosureContext>();
    let expanded = move || context.open.get().to_string();
    let toggle = move |_| {
        let next = !context.open.get_untracked();
        context.open.set(next);
        if let Some(callback) = context.on_open_change {
            callback.run(next);
        }
    };

    view! {
        <button type="button" aria-expanded=expanded on:click=toggle>
            {children()}
        </button>
    }
}

#[component]
pub fn DisclosurePanel(children: ChildrenFn) -> impl IntoView {
    let context = expect_context::<DisclosureContext>();
    let panel = NodeRef::<html::Div>::new();
    let height = RwSignal::new(0);
    let is_open = move || context.open.get();
    let style = move || panel_height_style(height.get());

    Effect::new(move |_| {
        let Some(element) = panel.get() else {
            return;
        };
        height.set(element.scroll_height());
    });

    view! {
        <Show when=is_open>
            <div node_ref=panel style=style>
                {children()}
            </div>
        </Show>
    }
}
```

```rust dioxus src/components/disclosure.rs
use dioxus::prelude::*;

#[derive(Clone, Copy)]
struct DisclosureContext {
    open: Signal<bool>,
    on_open_change: Option<EventHandler<bool>>,
}

fn panel_height_style(height: f64) -> String {
    format!("--panel-height: {height}px")
}

#[component]
pub fn Disclosure(on_open_change: Option<EventHandler<bool>>, children: Element) -> Element {
    let open = use_signal(|| false);
    use_context_provider(|| DisclosureContext {
        open,
        on_open_change,
    });

    rsx! {
        div { "data-slot": "disclosure", {children} }
    }
}

#[component]
pub fn DisclosureTrigger(children: Element) -> Element {
    let mut context = use_context::<DisclosureContext>();
    let is_open = context.open.cloned();
    let toggle = move |_| {
        let next = !context.open.cloned();
        context.open.set(next);
        if let Some(handler) = context.on_open_change {
            handler.call(next);
        }
    };

    rsx! {
        button {
            r#type: "button",
            aria_expanded: "{is_open}",
            onclick: toggle,
            {children}
        }
    }
}

#[component]
pub fn DisclosurePanel(children: Element) -> Element {
    let context = use_context::<DisclosureContext>();
    let mut height = use_signal(|| 0.0);
    let is_open = context.open.cloned();
    let style = panel_height_style(height());

    rsx! {
        if is_open {
            div {
                style,
                onmounted: move |event| async move {
                    let measured = event.get_client_rect().await;
                    let Ok(rect) = measured else {
                        return;
                    };
                    height.set(rect.height());
                },
                {children}
            }
        }
    }
}
```

## The gallery's catalogue

`KIT_GROUPS` in `gallery/<flavour>/src/kit.rs` lists every unit of ndekoui's catalogue, in its order, from the start. A unit with no Rust version draws `not_ported`, and a group shows once the registry has one of its units. Porting a unit touches three places, so several ports can land side by side without conflicts:

- the demo in its own file, `gallery/<flavour>/src/kit/<unit>_demo.rs`, with the React demo's name as the component and a `render` function that draws it;
- a `mod <unit>_demo;` line in `kit.rs`;
- the unit's `demo:` line, from `not_ported` to `<unit>_demo::render`.

## Before you commit

- Both flavours, their gallery entries, the item's `parity.json` row and its entry in each `registry/<flavour>/items.toml` go in one commit. The entry gives the crates the item's files name, such as `crates = ["ndekoui-leptos"]`.
- Then run `cargo xtask build-registry`, and commit `dist/r` on its own (`chore(registry): rebuild`).
- Run every check of [ARCHITECTURE.md](ARCHITECTURE.md#checks), and write each result in the item's `parity.json` row, `not run` included.
- Write each deliberate difference from the React item, and each gap, in the progress record with its reason.
