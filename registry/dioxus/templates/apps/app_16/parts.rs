use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::avatar_art::AvatarArt;

use super::model::{Choice, Studio};

const TAB: &str = "focus-visible:ring-ring/25 shrink-0 cursor-pointer rounded-md px-2.5 py-1.5 text-left text-[13px] font-medium whitespace-nowrap outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const OPTION: &str = "focus-visible:ring-ring/25 flex min-w-0 cursor-pointer flex-col items-center gap-2 rounded-lg p-2.5 outline-none transition-[background-color,box-shadow,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.97] motion-reduce:transition-none";

fn tab_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.07] text-foreground";
    }
    "text-muted-foreground hover:bg-foreground/5 hover:text-foreground"
}

fn option_look_of(is_chosen: bool) -> &'static str {
    if is_chosen {
        return "bg-primary/10 ring-primary ring-2";
    }
    "bg-foreground/[0.03] hover:bg-foreground/[0.06]"
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("true");
    }
    None
}

#[component]
pub fn PartTabs(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let tabs = studio.read().tabs();
    let current = studio.read().tab;
    rsx! {
        nav { "aria-label": "Parts", class: "flex shrink-0 gap-0.5 overflow-x-auto px-3 py-1 @3xl:flex-col @3xl:px-0",
            for tab in tabs {
                button {
                    key: "{tab.label()}",
                    r#type: "button",
                    "aria-current": current_of(tab == current),
                    onclick: move |_| studio.write().tab = tab,
                    class: cn(&[TAB, tab_look_of(tab == current)]),
                    "{tab.label()}"
                }
            }
        }
    }
}

#[component]
fn PartOption(choice: Choice, studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let index = choice.index;
    rsx! {
        button {
            r#type: "button",
            aria_pressed: "{choice.is_chosen}",
            onclick: move |_| studio.write().choose(index),
            class: cn(&[OPTION, option_look_of(choice.is_chosen)]),
            AvatarArt { options: choice.art, class: "size-14" }
            span { class: "w-full truncate text-center text-xs font-medium", "{choice.label}" }
        }
    }
}

#[component]
pub fn PartOptions(studio: Signal<Studio>) -> Element {
    let choices = studio.read().choices();
    let title = studio.read().tab.label();
    rsx! {
        div { role: "group", aria_label: title, class: "grid grid-cols-3 gap-2 p-1 @lg:grid-cols-4 @3xl:grid-cols-2 @5xl:grid-cols-3",
            for choice in choices {
                PartOption { key: "{title}-{choice.index}", choice, studio }
            }
        }
    }
}
