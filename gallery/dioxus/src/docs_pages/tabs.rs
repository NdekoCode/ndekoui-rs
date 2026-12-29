use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::tabs::{
    TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsPanel as TabsPanelPrimitive, TabsTab as TabsTabPrimitive,
};

pub use ndekoui_dioxus::tabs::Tabs;

const LIST: &str = "text-foreground relative inline-flex w-fit items-center gap-0.5";

const INDICATOR: &str = "bg-card dark:bg-foreground/[0.09] pointer-events-none absolute top-0 left-0 h-(--active-tab-height) w-(--active-tab-width) translate-x-(--active-tab-left) translate-y-(--active-tab-top) rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.08)] transition-[translate,width] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

const TAB: &str = "ring-offset-background focus-visible:ring-ring group text-muted-foreground hover:text-foreground data-active:text-foreground relative z-10 inline-flex h-8 items-center justify-center rounded-full px-3.5 text-[13px] font-medium whitespace-nowrap transition-colors focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-hidden disabled:pointer-events-none disabled:opacity-50";

const PANEL: &str = "focus-visible:ring-ring ring-offset-background relative mt-3 rounded-xl focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-hidden";

#[component]
pub fn TabsList(#[props(default)] class: &'static str, children: Element) -> Element {
    let classes = cn(&[LIST, class]);
    rsx! {
        TabsListPrimitive { activate_on_focus: true, class: classes,
            {children}
            TabsIndicatorPrimitive { class: INDICATOR }
        }
    }
}

#[component]
pub fn TabsTrigger(
    value: &'static str,
    #[props(default)] class: &'static str,
    children: Element,
) -> Element {
    let classes = cn(&[TAB, class]);
    rsx! {
        TabsTabPrimitive { value, class: classes, {children} }
    }
}

#[component]
pub fn TabsContent(
    value: &'static str,
    #[props(into, default)] class: String,
    children: Element,
) -> Element {
    let classes = cn(&[PANEL, &class]);
    rsx! {
        TabsPanelPrimitive { value, class: classes, {children} }
    }
}
