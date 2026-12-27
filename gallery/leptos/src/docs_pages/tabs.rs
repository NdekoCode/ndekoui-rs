use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::tabs::{
    TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsPanel as TabsPanelPrimitive, TabsTab as TabsTabPrimitive,
};

pub use ndekoui_leptos::tabs::Tabs;

const LIST: &str = "hairline-b border-border text-foreground relative inline-flex h-10 w-full items-center justify-start bg-transparent";

const INDICATOR: &str = "before:bg-foreground pointer-events-none absolute bottom-0 left-0 flex h-0.5 w-(--active-tab-width) translate-x-(--active-tab-left) justify-center transition-[translate,width] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none before:h-0.5 before:w-4/5 before:rounded-full";

const TAB: &str = "ring-offset-background focus-visible:ring-ring group text-muted-foreground hover:text-foreground data-active:text-foreground relative inline-flex h-10 items-center justify-center rounded-none bg-transparent px-4 py-1 pt-2 pb-3 text-[13px] font-medium whitespace-nowrap transition-colors focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-hidden disabled:pointer-events-none disabled:opacity-50";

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
    #[prop(optional)] class: &'static str,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = cn(&[PANEL, class]);
    view! {
        <TabsPanelPrimitive value=value class=classes>
            {children()}
        </TabsPanelPrimitive>
    }
}
