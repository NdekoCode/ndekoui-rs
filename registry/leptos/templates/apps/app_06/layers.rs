use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{EyeIcon, EyeOffIcon, IconProps, LockIcon, UnlockIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{Shape, Tool};
use super::store::{Store, act};
use super::tool_dock::icon_of;

const ROW: &str = "group/layer hover:bg-foreground/[0.04] data-chosen:bg-primary/10 data-chosen:text-primary-ink flex h-8 items-center rounded-md pe-0.5 transition-colors duration-150";

const PICK: &str = "focus-visible:ring-ring/40 flex h-full min-w-0 flex-1 cursor-pointer items-center gap-2 rounded-md px-2 text-start text-[13px] outline-none focus-visible:ring-[3px] [&>svg]:size-3.5 [&>svg]:shrink-0 [&>svg]:opacity-70";

const MARK: &str = "text-muted-foreground size-7 opacity-0 group-hover/layer:opacity-100 focus-visible:opacity-100 aria-pressed:opacity-100 pointer-coarse:opacity-100";

fn name_look_of(is_hidden: bool) -> &'static str {
    if is_hidden {
        return "text-muted-foreground truncate";
    }
    "truncate"
}

#[component]
fn LayerRow(store: Store, id: u32) -> impl IntoView {
    let shape = Memo::new(move |_| store.with(|studio| studio.shape(id).cloned()));
    let is_chosen = Memo::new(move |_| store.with(|studio| studio.is_selected(id)));
    let is_hidden =
        Memo::new(move |_| shape.with(|shape| shape.as_ref().is_some_and(|shape| shape.is_hidden)));
    let is_locked =
        Memo::new(move |_| shape.with(|shape| shape.as_ref().is_some_and(|shape| shape.is_locked)));
    let name = Memo::new(move |_| {
        let name = shape.with(|shape| shape.as_ref().map(|shape| shape.name.clone()));
        name.unwrap_or_default()
    });
    let kind = shape.with_untracked(|shape| shape.as_ref().map(|shape: &Shape| shape.kind));
    let icon = kind.map(|kind| {
        let icon = icon_of(Tool::Draw(kind));
        icon(IconProps::builder().build())
    });
    let pick = move |event: ev::MouseEvent| {
        let adds = event.shift_key();
        act(store, |studio| studio.select(id, adds));
    };
    view! {
        <li class=ROW data-chosen=move || is_chosen.get().then_some("true")>
            <button
                type="button"
                class=PICK
                aria-pressed=move || is_chosen.get().to_string()
                on:click=pick
            >
                {icon}
                <span class=move || name_look_of(is_hidden.get())>{move || name.get()}</span>
            </button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class=MARK
                attr:aria-label=move || format!("Lock {}", name.get())
                attr:aria-pressed=move || is_locked.get().to_string()
                on_click=move |_: ev::MouseEvent| act(store, |studio| studio.toggle_locked(id))
            >
                <Show when=move || is_locked.get() fallback=|| view! { <UnlockIcon /> }>
                    <LockIcon />
                </Show>
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class=MARK
                attr:aria-label=move || format!("Hide {}", name.get())
                attr:aria-pressed=move || is_hidden.get().to_string()
                on_click=move |_: ev::MouseEvent| act(store, |studio| studio.toggle_hidden(id))
            >
                <Show when=move || is_hidden.get() fallback=|| view! { <EyeIcon /> }>
                    <EyeOffIcon />
                </Show>
            </Button>
        </li>
    }
}

#[component]
pub fn Layers(store: Store) -> impl IntoView {
    let ids = Memo::new(move |_| {
        store.with(|studio| {
            let shapes = studio.shapes.iter().rev();
            shapes.map(|shape| shape.id).collect::<Vec<u32>>()
        })
    });
    let count = move || count_of(ids.with(Vec::len), "layer", None);
    let empty = || {
        view! {
            <p class="text-muted-foreground px-2 text-[13px] text-balance">
                "The page is empty. Pick a shape below and draw on it."
            </p>
        }
    };
    view! {
        <div class="flex min-h-0 w-full flex-1 flex-col gap-2">
            <div class="flex h-8 shrink-0 items-center justify-between px-2">
                <h2 class="text-[13px] font-medium">"Layers"</h2>
                <span class="text-muted-foreground text-xs tabular-nums">{count}</span>
            </div>
            <Show when=move || ids.with(|ids| !ids.is_empty()) fallback=empty>
                <ul class="flex min-h-0 flex-1 flex-col gap-px overflow-y-auto">
                    <For
                        each=move || ids.get()
                        key=|id| *id
                        children=move |id| view! { <LayerRow store=store id=id /> }
                    />
                </ul>
            </Show>
        </div>
    }
}
