#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::Orientation;
use ndekoui_leptos::cn;
use ndekoui_leptos::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsPanel as TabsPanelPrimitive, TabsTab as TabsTabPrimitive,
};

const TABS: &str = "flex flex-col gap-3 data-[orientation=vertical]:flex-row";

const LIST_GROUP: &str = "group/tabs-list";

const UNDERLINE_LIST: &str = "relative flex items-center gap-5 hairline-b border-border";

const SEGMENTED_LIST: &str =
    "relative inline-flex w-fit items-center gap-0.5 rounded-lg bg-foreground/[0.05] p-0.5";

const UNDERLINE_INDICATOR: &str = "pointer-events-none absolute bottom-0 left-0 h-0.5 w-(--active-tab-width) translate-x-(--active-tab-left) rounded-full bg-primary transition-[translate,width] duration-300 ease-(--ease-out-strong)";

const SEGMENTED_INDICATOR: &str = "pointer-events-none absolute left-0 top-0 h-(--active-tab-height) w-(--active-tab-width) translate-x-(--active-tab-left) translate-y-(--active-tab-top) rounded-md bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 transition-[translate,width,height] duration-200 ease-(--ease-out-strong) dark:bg-foreground/[0.09] dark:ring-foreground/15";

/// The look of a tab, for a tab another part draws.
pub const TAB: &str = "relative z-10 inline-flex shrink-0 cursor-pointer select-none items-center justify-center gap-1.5 whitespace-nowrap text-[13px] font-medium text-muted-foreground outline-none transition-colors duration-150 hover:text-foreground data-active:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25 data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 group-data-[variant=underline]/tabs-list:h-9 group-data-[variant=underline]/tabs-list:rounded-sm group-data-[variant=underline]/tabs-list:px-0.5 group-data-[variant=segmented]/tabs-list:h-7 group-data-[variant=segmented]/tabs-list:rounded-md group-data-[variant=segmented]/tabs-list:px-3";

const PANEL: &str =
    "focus-visible:ring-ring/25 flex-1 rounded-md outline-none focus-visible:ring-[3px]";

const UNDERLINE: &str = "underline";

const SEGMENTED: &str = "segmented";

/// How a tab list is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsListVariant {
    /// The tabs sit on a hairline, and a bar slides under the chosen one.
    #[default]
    Underline,
    /// The tabs sit in a tray, and a raised card slides behind the chosen
    /// one.
    Segmented,
}

impl TabsListVariant {
    /// The value of the list's `data-variant`, which its tabs read.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Underline => UNDERLINE,
            Self::Segmented => SEGMENTED,
        }
    }

    fn list_class(self) -> &'static str {
        match self {
            Self::Underline => UNDERLINE_LIST,
            Self::Segmented => SEGMENTED_LIST,
        }
    }

    fn indicator_class(self) -> &'static str {
        match self {
            Self::Underline => UNDERLINE_INDICATOR,
            Self::Segmented => SEGMENTED_INDICATOR,
        }
    }
}

/// Tabs that show one panel at a time: the list above its panels, or beside
/// them when vertical. `value` holds the chosen tab for the caller, and
/// `default_value` gives the first one. Other attributes reach the `<div>`
/// through `attr:`.
#[component]
pub fn Tabs(
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] default_value: MaybeProp<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] orientation: Signal<Orientation>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[TABS, &caller_classes])
    });

    view! {
        <TabsPrimitive
            value=value
            default_value=default_value
            nostrip:on_value_change=on_value_change
            orientation=orientation
            class=classes
            attr:data-slot="tabs"
        >
            {children()}
        </TabsPrimitive>
    }
}

/// The row of tabs, drawn as `variant`, with the indicator that slides to
/// the chosen tab. Other attributes reach the `<div>` through `attr:`.
#[component]
pub fn TabsList(
    #[prop(into, optional)] variant: Signal<TabsListVariant>,
    #[prop(into, optional)] activate_on_focus: Signal<bool>,
    #[prop(into, default = Signal::stored(true))] loop_focus: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let current = variant.get();
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[LIST_GROUP, current.list_class(), &caller_classes])
    });
    let indicator_classes = Signal::derive(move || {
        let current = variant.get();
        current.indicator_class().to_string()
    });
    let variant_name = move || {
        let current = variant.get();
        current.as_str()
    };

    view! {
        <TabsListPrimitive
            activate_on_focus=activate_on_focus
            loop_focus=loop_focus
            class=classes
            attr:data-slot="tabs-list"
            attr:data-variant=variant_name
        >
            {children()}
            <TabsIndicatorPrimitive class=indicator_classes attr:data-slot="tabs-indicator" />
        </TabsListPrimitive>
    }
}

/// A tab that shows the panel of the same `value`. Other attributes reach
/// the `<button>` through `attr:`.
#[component]
pub fn TabsTab(
    #[prop(into)] value: String,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[TAB, &caller_classes])
    });

    view! {
        <TabsTabPrimitive
            value=value
            disabled=disabled
            id=id
            class=classes
            attr:data-slot="tabs-tab"
        >
            {children()}
        </TabsTabPrimitive>
    }
}

/// The panel a tab of the same `value` shows. Other attributes reach the
/// `<div>` through `attr:`.
#[component]
pub fn TabsPanel(
    #[prop(into)] value: String,
    #[prop(optional)] keep_mounted: bool,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[PANEL, &caller_classes])
    });

    view! {
        <TabsPanelPrimitive
            value=value
            keep_mounted=keep_mounted
            id=id
            class=classes
            attr:data-slot="tabs-panel"
        >
            {children()}
        </TabsPanelPrimitive>
    }
}

/// `TabsPanel`, by the other name ndekoui exports it under.
#[allow(unused_imports, reason = "an app uses one of the two names")]
pub use self::TabsPanel as TabsContent;
/// `TabsTab`, by the other name ndekoui exports it under.
#[allow(unused_imports, reason = "an app uses one of the two names")]
pub use self::TabsTab as TabsTrigger;
