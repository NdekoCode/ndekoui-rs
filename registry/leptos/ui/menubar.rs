#![allow(
    dead_code,
    unused_imports,
    reason = "a project uses only some of the parts"
)]

use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::{cn, use_id};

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

#[derive(Clone, Copy)]
struct MenubarState {
    id: StoredValue<String>,
    open: RwSignal<Option<String>>,
    order: StoredValue<Vec<String>>,
    is_kept: StoredValue<bool>,
    is_by_key: StoredValue<bool>,
}

fn focus_trigger(bar: &str, value: &str) {
    let selector = format!("[data-menubar=\"{bar}\"] [data-menubar-item=\"{value}\"] button");
    let found = document().query_selector(&selector).ok().flatten();
    focus_element(found);
}

fn focus_element(found: Option<Element>) {
    let target = found.and_then(|found| found.dyn_into::<HtmlElement>().ok());
    if let Some(target) = target {
        let _ = target.focus();
    }
}

impl MenubarState {
    fn step(self, own: &str, step: isize) {
        let next = self
            .order
            .with_value(|order| neighbour_of(order, own, step));
        let Some(next) = next else {
            return;
        };
        let is_showing = self.open.with_untracked(Option::is_some);
        if is_showing {
            self.is_by_key.set_value(true);
            self.open.set(Some(next));
            return;
        }
        focus_trigger(&self.id.get_value(), &next);
    }

    fn keep(self) {
        self.is_kept.set_value(true);
    }

    fn focus_items(self, items: HtmlElement) {
        let was_by_key = self.is_by_key.get_value();
        self.is_by_key.set_value(false);
        if !was_by_key {
            let active = document().active_element();
            let is_inside = items.contains(active.as_deref());
            if !is_inside {
                let _ = items.focus();
            }
            return;
        }
        let first = items.query_selector("[role^=menuitem]").ok().flatten();
        focus_element(first);
    }

    fn take_kept(self) -> bool {
        let was_kept = self.is_kept.get_value();
        self.is_kept.set_value(false);
        was_kept
    }
}

#[component]
pub fn Menubar(
    #[prop(into)] label: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let id = use_id();
    let bar = MenubarState {
        id: StoredValue::new(id.clone()),
        open: RwSignal::new(None),
        order: StoredValue::new(Vec::new()),
        is_kept: StoredValue::new(false),
        is_by_key: StoredValue::new(false),
    };
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[BAR, &caller_classes])
    };
    view! {
        <div role="menubar" aria-label=label data-menubar=id class=classes>
            <Provider value=bar>{children()}</Provider>
        </div>
    }
}

#[derive(Clone, Copy)]
struct MenuValue(StoredValue<String>);

#[component]
pub fn MenubarMenu(
    #[prop(into)] value: String,
    #[prop(into)] label: String,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let bar = expect_context::<MenubarState>();
    let own = StoredValue::new(value.clone());
    bar.order.update_value(|order| order.push(value.clone()));
    let gone = value.clone();
    on_cleanup(move || {
        bar.order
            .try_update_value(|order| order.retain(|value| *value != gone));
    });
    let is_open = Signal::derive(move || bar.open.get() == Some(own.get_value()));
    let change = move |next: bool| {
        if next {
            bar.open.set(Some(own.get_value()));
            return;
        }
        let is_still_own = bar.open.get_untracked() == Some(own.get_value());
        if is_still_own {
            bar.open.set(None);
        }
    };
    let glide = move |_: ev::PointerEvent| {
        let shown = bar.open.get_untracked();
        let is_other = shown.is_some_and(|shown| shown != own.get_value());
        if is_other && !disabled.get_untracked() {
            bar.open.set(Some(own.get_value()));
        }
    };
    let press_trigger = move |event: ev::KeyboardEvent| {
        let Some(step) = step_of_key(&event.key()) else {
            return;
        };
        event.prevent_default();
        bar.step(&own.get_value(), step);
    };
    let press_inside = move |event: ev::KeyboardEvent| {
        let is_kept = bar.take_kept();
        let Some(step) = step_of_key(&event.key()) else {
            return;
        };
        if !is_kept {
            bar.step(&own.get_value(), step);
        }
    };
    let label = StoredValue::new(label);
    let children = StoredValue::new(children);
    view! {
        <DropdownMenu open=is_open on_open_change=change modal=false disabled=disabled>
            <span
                data-menubar-item=value
                class="flex shrink-0"
                on:pointerenter=glide
                on:keydown=press_trigger
            >
                <DropdownMenuTrigger attr:role="menuitem" class=TRIGGER disabled=disabled>
                    {label.get_value()}
                </DropdownMenuTrigger>
            </span>
            <DropdownMenuContent class=class>
                <Provider value=MenuValue(own)>
                    <MenubarItems on_key=press_inside>
                        {children.with_value(|children| children())}
                    </MenubarItems>
                </Provider>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn MenubarItems(
    #[prop(into)] on_key: Callback<ev::KeyboardEvent>,
    children: Children,
) -> impl IntoView {
    let bar = expect_context::<MenubarState>();
    let items = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        let Some(items) = items.get() else {
            return;
        };
        let timer = start_timeout(move || bar.focus_items(items.into()), FOCUS_DELAY_MS);
        on_cleanup(move || timer.clear());
    });
    view! {
        <div
            node_ref=items
            role="presentation"
            tabindex="-1"
            class="outline-none"
            on:keydown=move |event| on_key.run(event)
        >
            {children()}
        </div>
    }
}

#[component]
pub fn MenubarSubTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let bar = expect_context::<MenubarState>();
    let press_key = move |event: ev::KeyboardEvent| {
        let is_right = event.key() == "ArrowRight";
        if is_right {
            bar.keep();
        }
    };
    view! {
        <div role="presentation" on:keydown=press_key>
            <DropdownMenuSubTrigger class=class disabled=disabled>
                {children()}
            </DropdownMenuSubTrigger>
        </div>
    }
}

#[component]
pub fn MenubarSubContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let bar = expect_context::<MenubarState>();
    let menu = expect_context::<MenuValue>();
    let children = StoredValue::new(children);
    let press_key = move |event: ev::KeyboardEvent| {
        let Some(step) = step_of_key(&event.key()) else {
            return;
        };
        if step > 0 {
            bar.step(&menu.0.get_value(), step);
        }
    };
    view! {
        <DropdownMenuSubContent class=class>
            <div role="presentation" on:keydown=press_key>
                {children.with_value(|children| children())}
            </div>
        </DropdownMenuSubContent>
    }
}
