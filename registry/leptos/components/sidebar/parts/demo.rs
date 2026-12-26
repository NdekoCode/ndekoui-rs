use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{BoxIcon, Icon, IconProps};

use crate::components::sidebar::parts::pages::{Page, Record};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::sidebar::{
    SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarTrigger,
};

const FRAME: &str = "bg-card hairline-ring ring-border relative h-[36rem] w-full min-w-0 max-w-4xl overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const BAR: &str = "flex h-12 shrink-0 items-center gap-2 px-3";

const BODY: &str = "flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-4 pb-4 transition-opacity duration-200 starting:opacity-0 motion-reduce:transition-none";

const RECORD: &str = "bg-foreground/[0.03] flex items-center gap-3 rounded-lg px-3 py-2.5";

const BRAND: &str = "flex h-8 min-w-0 items-center gap-2 overflow-hidden px-1 whitespace-nowrap";

const BRAND_TILE: &str = "bg-primary text-primary-foreground flex size-6 shrink-0 items-center justify-center rounded-md";

pub fn glyph(icon: Icon) -> AnyView {
    icon(IconProps::builder().build())
}

#[component]
pub fn DemoFrame(children: Children) -> impl IntoView {
    view! { <div class=FRAME>{children()}</div> }
}

#[component]
pub fn PageBar(
    #[prop(into)] title: Signal<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let actions = children.map(|children| children());
    view! {
        <div class=BAR>
            <SidebarTrigger />
            <h2 class="min-w-0 flex-1 truncate text-sm font-medium">{move || title.get()}</h2>
            {actions}
        </div>
    }
}

#[component]
pub fn RecordList(records: &'static [Record]) -> impl IntoView {
    let rows = records.iter().map(|record| {
        view! {
            <li class=RECORD>
                <div class="min-w-0 flex-1">
                    <p class="truncate text-[13px] font-medium">{record.title}</p>
                    <p class="text-muted-foreground truncate text-xs">{record.hint}</p>
                </div>
                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{record.meta}</span>
            </li>
        }
    });
    view! { <ul class="flex flex-col gap-1.5">{rows.collect_view()}</ul> }
}

#[component]
fn PageBody(page: &'static Page) -> impl IntoView {
    view! {
        <div class=BODY>
            <p class="text-muted-foreground text-[13px]">{page.summary}</p>
            <RecordList records=page.records />
        </div>
    }
}

#[component]
pub fn PageView(
    #[prop(into)] page: Signal<&'static Page>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let actions = children.map(|children| children());
    let title = Signal::derive(move || page.get().label.to_string());
    view! {
        <PageBar title=title>{actions}</PageBar>
        {move || view! { <PageBody page=page.get() /> }}
    }
}

#[component]
pub fn PageButton(
    page: &'static Page,
    active: RwSignal<String>,
    #[prop(into, optional)] count: Signal<u32>,
) -> impl IntoView {
    let is_active = Signal::derive(move || active.get() == page.id);
    let has_count = move || count.get() > 0;
    let open = move |_: ev::MouseEvent| active.set(page.id.to_string());
    view! {
        <SidebarMenuItem>
            <SidebarMenuButton is_active=is_active tooltip=page.label on_click=open>
                {glyph(page.icon)}
                <span class="min-w-0 flex-1 truncate">{page.label}</span>
            </SidebarMenuButton>
            <Show when=has_count>
                <SidebarMenuBadge>{move || count.get()}</SidebarMenuBadge>
            </Show>
        </SidebarMenuItem>
    }
}

#[component]
pub fn BrandRow(#[prop(into)] name: Signal<String>) -> impl IntoView {
    view! {
        <div class=BRAND>
            <span class=BRAND_TILE>
                <BoxIcon class="size-3.5" />
            </span>
            <span class="min-w-0 flex-1 truncate text-sm font-semibold transition-opacity duration-150 group-data-[collapsed=icon]/sidebar:opacity-0">{move || name.get()}</span>
        </div>
    }
}

#[component]
pub fn PersonFace(
    #[prop(into)] name: Signal<String>,
    #[prop(into)] hint: Signal<String>,
) -> impl IntoView {
    view! {
        <Avatar class="size-6" seed=name />
        <span class="flex min-w-0 flex-1 flex-col">
            <span class="truncate text-[13px] font-medium">{move || name.get()}</span>
            <span class="text-muted-foreground truncate text-xs font-normal">
                {move || hint.get()}
            </span>
        </span>
    }
}
