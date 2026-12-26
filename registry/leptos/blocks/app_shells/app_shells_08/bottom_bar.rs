use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{IconProps, MenuIcon};

use crate::components::ui::sidebar::use_sidebar;

use super::glyphs::icon_of;
use super::model::{PAGES, Page, Shell};
use super::top_bar::current_of;

const BAR: &str =
    "bg-card hairline-t border-border flex shrink-0 gap-1 px-2 pt-1 pb-2 @3xl/sidebar:hidden";

const ITEM: &str = "focus-visible:ring-ring/25 relative flex min-w-0 flex-1 cursor-pointer flex-col items-center gap-1 rounded-md py-1.5 text-xs font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-5";

const COUNT: &str = "bg-primary text-primary-foreground absolute top-0.5 left-1/2 ml-1.5 flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[10px] font-semibold tabular-nums";

fn ink_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-primary-ink";
    }
    "text-muted-foreground"
}

#[component]
fn BottomItem(page: Page, shell: RwSignal<Shell>) -> impl IntoView {
    let is_active = Memo::new(move |_| shell.with(|shell| shell.page == page));
    let left = Memo::new(move |_| shell.with(Shell::left_today));
    let is_counted = move || {
        let is_today = page == Page::Today;
        is_today && left.get() > 0
    };
    view! {
        <button
            type="button"
            aria-current=move || current_of(is_active.get())
            on:click=move |_| shell.update(|shell| shell.open(page))
            class=move || cn(&[ITEM, ink_of(is_active.get())])
        >
            {icon_of(page)(IconProps::builder().build())}
            {page.label()}
            <Show when=is_counted>
                <span class=COUNT>{move || left.get()}</span>
            </Show>
        </button>
    }
}

#[component]
pub fn BottomBar(shell: RwSignal<Shell>) -> impl IntoView {
    let sidebar = use_sidebar();
    let items = PAGES
        .into_iter()
        .map(|page| view! { <BottomItem page=page shell=shell /> })
        .collect_view();
    view! {
        <nav aria-label="Pages" class=BAR>
            {items}
            <button
                type="button"
                aria-label="Open the projects of this workspace"
                on:click=move |_| sidebar.open_sheet()
                class=cn(&[ITEM, ink_of(false)])
            >
                <MenuIcon />
                "More"
            </button>
        </nav>
    }
}
