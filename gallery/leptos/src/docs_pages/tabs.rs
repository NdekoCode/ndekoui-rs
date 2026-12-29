use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::tabs::{
    TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsPanel as TabsPanelPrimitive, TabsTab as TabsTabPrimitive,
};

pub use ndekoui_leptos::tabs::Tabs;

const LIST: &str = "text-foreground relative inline-flex w-fit items-center gap-0.5";

const INDICATOR: &str = "bg-card dark:bg-foreground/[0.09] pointer-events-none absolute top-0 left-0 h-(--active-tab-height) w-(--active-tab-width) translate-x-(--active-tab-left) translate-y-(--active-tab-top) rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.08)] transition-[translate,width] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

const TAB: &str = "ring-offset-background focus-visible:ring-ring group text-muted-foreground hover:text-foreground data-active:text-foreground relative z-10 inline-flex h-8 items-center justify-center rounded-full px-3.5 text-[13px] font-medium whitespace-nowrap transition-colors focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-hidden disabled:pointer-events-none disabled:opacity-50";

const PANEL: &str = "focus-visible:ring-ring ring-offset-background relative mt-3 rounded-xl focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-hidden";

#[component]
pub fn TabsList(#[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    let classes = cn(&[LIST, class]);
    view! {
        <TabsListPrimitive activate_on_focus=true class=classes>
            {children()}
            <TabsIndicatorPrimitive class=INDICATOR />
        </TabsListPrimitive>
    }
}

#[component]
pub fn TabsTrigger(
    value: &'static str,
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    let classes = cn(&[TAB, class]);
    view! {
        <TabsTabPrimitive value=value class=classes>
            {children()}
        </TabsTabPrimitive>
    }
}

#[component]
pub fn TabsContent(
    value: &'static str,
    #[prop(into, optional)] class: String,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = cn(&[PANEL, &class]);
    view! {
        <TabsPanelPrimitive value=value class=classes>
            {children()}
        </TabsPanelPrimitive>
    }
}
