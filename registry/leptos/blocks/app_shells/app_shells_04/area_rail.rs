use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BoxIcon, IconProps};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::tooltip::{Side, Tooltip, TooltipContent, TooltipTrigger};

use super::glyphs::icon_of_area;
use super::model::{AREAS, Area, Desk};

const RAIL: &str = "hairline-r border-border bg-sidebar hidden w-14 shrink-0 flex-col items-center gap-1 py-3 @3xl/sidebar:flex";

const MARK: &str = "bg-primary text-primary-foreground mb-3 flex size-8 items-center justify-center rounded-lg [&_svg]:size-4";

const AREA: &str = "focus-visible:ring-ring/25 flex cursor-pointer items-center justify-center rounded-md outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-[1.125rem]";

const TABS: &str = "bg-foreground/[0.04] grid grid-cols-3 gap-1 rounded-lg p-1 @3xl/sidebar:hidden";

fn look_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.08] text-foreground";
    }
    "text-muted-foreground hover:bg-foreground/5 hover:text-foreground"
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("true");
    }
    None
}

#[component]
fn RailItem(area: Area, desk: RwSignal<Desk>) -> impl IntoView {
    let is_active = Memo::new(move |_| desk.with(|desk| desk.area == area));
    let classes = Signal::derive(move || cn(&[AREA, "size-10", look_of(is_active.get())]));
    view! {
        <Tooltip>
            <TooltipTrigger
                plain=true
                class=classes
                attr:aria-label=area.label()
                attr:aria-current=move || current_of(is_active.get())
                on_click=move |_| desk.update(|desk| desk.open_area(area))
            >
                {icon_of_area(area)(IconProps::builder().build())}
            </TooltipTrigger>
            <TooltipContent side=Side::Right>{area.label()}</TooltipContent>
        </Tooltip>
    }
}

#[component]
pub fn AreaRail(desk: RwSignal<Desk>) -> impl IntoView {
    let items = AREAS
        .into_iter()
        .map(|area| view! { <RailItem area=area desk=desk /> })
        .collect_view();
    view! {
        <nav aria-label="Areas" class=RAIL>
            <span aria-hidden="true" class=MARK>
                <BoxIcon />
            </span>
            {items}
            <Avatar seed="Sana Whitlock" class="mt-auto size-8" />
        </nav>
    }
}

#[component]
fn TabItem(area: Area, desk: RwSignal<Desk>) -> impl IntoView {
    let is_active = Memo::new(move |_| desk.with(|desk| desk.area == area));
    let classes = move || {
        cn(&[
            AREA,
            "h-11 flex-col gap-0.5 text-[11px] font-medium",
            look_of(is_active.get()),
        ])
    };
    view! {
        <button
            type="button"
            aria-current=move || current_of(is_active.get())
            on:click=move |_| desk.update(|desk| desk.open_area(area))
            class=classes
        >
            {icon_of_area(area)(IconProps::builder().build())}
            {area.label()}
        </button>
    }
}

#[component]
pub fn AreaTabs(desk: RwSignal<Desk>) -> impl IntoView {
    let items = AREAS
        .into_iter()
        .map(|area| view! { <TabItem area=area desk=desk /> })
        .collect_view();
    view! {
        <nav aria-label="Areas" class=TABS>
            {items}
        </nav>
    }
}
