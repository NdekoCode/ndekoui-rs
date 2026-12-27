use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::avatar_art::AvatarArt;

use super::model::{Studio, Tab};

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
fn PartTab(tab: Tab, studio: RwSignal<Studio>) -> impl IntoView {
    let is_active = Memo::new(move |_| studio.with(|studio| studio.tab == tab));
    view! {
        <button
            type="button"
            aria-current=move || current_of(is_active.get())
            on:click=move |_| studio.update(|studio| studio.tab = tab)
            class=move || cn(&[TAB, tab_look_of(is_active.get())])
        >
            {tab.label()}
        </button>
    }
}

#[component]
pub fn PartTabs(studio: RwSignal<Studio>) -> impl IntoView {
    let tabs = Memo::new(move |_| studio.with(Studio::tabs));
    let rows = move || {
        let tabs = tabs.get().into_iter();
        tabs.map(|tab| view! { <PartTab tab=tab studio=studio /> })
            .collect_view()
    };
    view! {
        <nav
            aria-label="Parts"
            class="flex shrink-0 gap-0.5 overflow-x-auto px-3 py-1 @3xl:flex-col @3xl:px-0"
        >
            {rows}
        </nav>
    }
}

#[component]
fn PartOption(tab: Tab, index: usize, studio: RwSignal<Studio>) -> impl IntoView {
    let choice = Memo::new(move |_| {
        let is_here = studio.with(|studio| studio.tab == tab);
        let choices = studio.with(Studio::choices);
        choices.into_iter().nth(index).filter(|_| is_here)
    });
    let shown = choice.get_untracked();
    let first = shown.clone().map(|choice| choice.art);
    let label = shown.map(|choice| choice.label);
    let is_chosen = Memo::new(move |_| {
        choice.with(|choice| choice.as_ref().is_some_and(|choice| choice.is_chosen))
    });
    let art = Signal::derive(move || {
        let art = choice.get().map(|choice| choice.art);
        art.or_else(|| first.clone())
            .unwrap_or_else(|| studio.with(Studio::art))
    });
    view! {
        <button
            type="button"
            aria-pressed=move || is_chosen.get().to_string()
            on:click=move |_| studio.update(|studio| studio.choose(index))
            class=move || cn(&[OPTION, option_look_of(is_chosen.get())])
        >
            <AvatarArt options=art class="size-14" />
            <span class="w-full truncate text-center text-xs font-medium">{label}</span>
        </button>
    }
}

#[component]
pub fn PartOptions(studio: RwSignal<Studio>) -> impl IntoView {
    let tab = Memo::new(move |_| studio.with(|studio| studio.tab));
    let options = move || {
        let tab = tab.get();
        let count = studio.with_untracked(|studio| studio.choices().len());
        (0..count)
            .map(|index| view! { <PartOption tab=tab index=index studio=studio /> })
            .collect_view()
    };
    view! {
        <div
            role="group"
            aria-label=move || tab.get().label()
            class="grid grid-cols-3 gap-2 p-1 @lg:grid-cols-4 @3xl:grid-cols-2 @5xl:grid-cols-3"
        >
            {options}
        </div>
    }
}
