#![allow(
    dead_code,
    unused_imports,
    reason = "a project uses only some of the parts"
)]

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::{cn, use_id};

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuSubContent, DropdownMenuSubTrigger,
    DropdownMenuTrigger,
};
pub use crate::components::ui::dropdown_menu::{
    DropdownMenuCheckboxItem as MenubarCheckboxItem, DropdownMenuGroup as MenubarGroup,
    DropdownMenuGroupLabel as MenubarGroupLabel, DropdownMenuItem as MenubarItem,
    DropdownMenuItemVariant as MenubarItemVariant, DropdownMenuLabel as MenubarLabel,
    DropdownMenuRadioGroup as MenubarRadioGroup, DropdownMenuRadioItem as MenubarRadioItem,
    DropdownMenuSeparator as MenubarSeparator, DropdownMenuShortcut as MenubarShortcut,
    DropdownMenuSub as MenubarSub,
};

const BAR: &str = "bg-card hairline-ring ring-border flex w-fit max-w-full items-center gap-0.5 overflow-x-auto rounded-lg p-0.5 [scrollbar-width:none]";

const TRIGGER: &str = "text-foreground hover:bg-foreground/5 data-popup-open:bg-foreground/[0.08] focus-visible:ring-ring/25 flex h-7 shrink-0 cursor-default items-center rounded-md px-2.5 text-[13px] whitespace-nowrap transition-colors duration-150 outline-none select-none focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50";

const FOCUS_DELAY_MS: u64 = 40;

fn step_of_key(key: &str) -> Option<isize> {
    match key {
        "ArrowLeft" => Some(-1),
        "ArrowRight" => Some(1),
        _ => None,
    }
}

fn neighbour_of(order: &[String], own: &str, step: isize) -> Option<String> {
    let at = order.iter().position(|value| value == own)?;
    let count = order.len() as isize;
    let next = (at as isize + step).rem_euclid(count);
    order.get(next as usize).cloned()
}

const FOCUS_TRIGGER: &str = r#"
const [bar, value] = await dioxus.recv();
const holder = document.querySelector(`[data-menubar="${bar}"] [data-menubar-item="${value}"]`);
holder?.querySelector("button")?.focus();
"#;

const FOCUS_ITEMS: &str = r#"
const [id, isByKey] = await dioxus.recv();
const items = document.getElementById(id);
const first = items?.querySelector("[role^=menuitem]");
const target = isByKey ? first : items;
const isInside = items?.contains(document.activeElement);
const isPlaced = isInside && !isByKey;
if (!isPlaced) {
  target?.focus({ preventScroll: true });
}
"#;

#[derive(Clone, Copy)]
struct MenubarState {
    id: CopyValue<String>,
    open: Signal<Option<String>>,
    order: CopyValue<Vec<String>>,
    is_kept: CopyValue<bool>,
    is_by_key: CopyValue<bool>,
}

impl MenubarState {
    fn step(self, own: &str, step: isize) {
        let next = neighbour_of(&self.order.peek(), own, step);
        let Some(next) = next else {
            return;
        };
        let mut open = self.open;
        let is_showing = open.peek().is_some();
        if is_showing {
            let mut is_by_key = self.is_by_key;
            is_by_key.set(true);
            open.set(Some(next));
            return;
        }
        let script = document::eval(FOCUS_TRIGGER);
        let _ = script.send((self.id.cloned(), next));
    }

    fn keep(self) {
        let mut is_kept = self.is_kept;
        is_kept.set(true);
    }

    fn focus_items(self, id: &str) {
        let mut is_by_key = self.is_by_key;
        let was_by_key = is_by_key.cloned();
        is_by_key.set(false);
        let script = document::eval(FOCUS_ITEMS);
        let _ = script.send((id, was_by_key));
    }

    fn take_kept(self) -> bool {
        let mut is_kept = self.is_kept;
        let was_kept = is_kept.cloned();
        is_kept.set(false);
        was_kept
    }
}

#[component]
pub fn Menubar(
    #[props(into)] label: String,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let id = use_id();
    let bar_id = id.clone();
    use_context_provider(|| MenubarState {
        id: CopyValue::new(bar_id),
        open: Signal::new(None),
        order: CopyValue::new(Vec::new()),
        is_kept: CopyValue::new(false),
        is_by_key: CopyValue::new(false),
    });
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[BAR, &caller_classes]);
    rsx! {
        div { role: "menubar", aria_label: label, "data-menubar": id, class: classes, {children} }
    }
}

#[derive(Clone, Copy)]
struct MenuValue(CopyValue<String>);

#[component]
pub fn MenubarMenu(
    #[props(into)] value: String,
    #[props(into)] label: String,
    #[props(default)] disabled: bool,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let bar = use_context::<MenubarState>();
    let own_value = value.clone();
    let own = use_hook(|| CopyValue::new(own_value));
    use_context_provider(|| MenuValue(own));
    use_hook(move || {
        let mut order = bar.order;
        order.write().push(own.cloned());
    });
    use_drop(move || {
        let mut order = bar.order;
        let gone = own.cloned();
        let Ok(mut listed) = order.try_write() else {
            return;
        };
        listed.retain(|value| *value != gone);
    });
    let is_open = (bar.open)() == Some(value.clone());
    let change = move |next: bool| {
        let mut open = bar.open;
        let own_value = own.cloned();
        if next {
            open.set(Some(own_value));
            return;
        }
        let is_still_own = *open.peek() == Some(own_value);
        if is_still_own {
            open.set(None);
        }
    };
    let glide = move |_: PointerEvent| {
        let mut open = bar.open;
        let own_value = own.cloned();
        let shown = open.peek().clone();
        let is_other = shown.is_some_and(|shown| shown != own_value);
        if is_other && !disabled {
            open.set(Some(own_value));
        }
    };
    let press_trigger = move |event: KeyboardEvent| {
        let Some(step) = step_of_key(&event.key().to_string()) else {
            return;
        };
        event.prevent_default();
        bar.step(&own.cloned(), step);
    };
    let press_inside = use_callback(move |event: KeyboardEvent| {
        let is_kept = bar.take_kept();
        let Some(step) = step_of_key(&event.key().to_string()) else {
            return;
        };
        if !is_kept {
            bar.step(&own.cloned(), step);
        }
    });
    rsx! {
        DropdownMenu { open: is_open, on_open_change: change, modal: false, disabled,
            span {
                "data-menubar-item": value,
                class: "flex shrink-0",
                onpointerenter: glide,
                onkeydown: press_trigger,
                DropdownMenuTrigger { role: "menuitem", class: TRIGGER, disabled, "{label}" }
            }
            DropdownMenuContent { class,
                MenubarItems { on_key: press_inside, {children} }
            }
        }
    }
}

#[component]
fn MenubarItems(on_key: EventHandler<KeyboardEvent>, children: Element) -> Element {
    let bar = use_context::<MenubarState>();
    let id = use_id();
    let own_id = id.clone();
    use_cleanup_effect(move || {
        let own_id = own_id.clone();
        let timer = start_timeout(move || bar.focus_items(&own_id), FOCUS_DELAY_MS);
        on_cleanup(move || timer.clear());
    });
    rsx! {
        div {
            id,
            role: "presentation",
            tabindex: "-1",
            class: "outline-none",
            onkeydown: move |event| on_key.call(event),
            {children}
        }
    }
}

#[component]
pub fn MenubarSubTrigger(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    children: Element,
) -> Element {
    let bar = use_context::<MenubarState>();
    let press_key = move |event: KeyboardEvent| {
        let is_right = event.key() == Key::ArrowRight;
        if is_right {
            bar.keep();
        }
    };
    rsx! {
        div { role: "presentation", onkeydown: press_key,
            DropdownMenuSubTrigger { class, disabled, {children} }
        }
    }
}

#[component]
pub fn MenubarSubContent(#[props(into)] class: Option<String>, children: Element) -> Element {
    let bar = use_context::<MenubarState>();
    let menu = use_context::<MenuValue>();
    let press_key = move |event: KeyboardEvent| {
        let Some(step) = step_of_key(&event.key().to_string()) else {
            return;
        };
        bar.keep();
        if step > 0 {
            bar.step(&menu.0.cloned(), step);
        }
    };
    rsx! {
        DropdownMenuSubContent { class,
            div { role: "presentation", onkeydown: press_key, {children} }
        }
    }
}
