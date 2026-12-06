#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::tabs::{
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
/// through `attributes`.
#[component]
pub fn Tabs(
    #[props(into)] value: Option<String>,
    #[props(into)] default_value: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    #[props(default)] orientation: Orientation,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TABS, &caller_classes]);

    rsx! {
        TabsPrimitive {
            value,
            default_value,
            on_value_change,
            orientation,
            class: classes,
            attributes,
            "data-slot": "tabs",
            {children}
        }
    }
}

/// The row of tabs, drawn as `variant`, with the indicator that slides to
/// the chosen tab. Other attributes reach the `<div>` through `attributes`.
#[component]
pub fn TabsList(
    #[props(default)] variant: TabsListVariant,
    #[props(default)] activate_on_focus: bool,
    #[props(default = true)] loop_focus: bool,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[LIST_GROUP, variant.list_class(), &caller_classes]);
    let indicator_classes = variant.indicator_class();

    rsx! {
        TabsListPrimitive {
            activate_on_focus,
            loop_focus,
            class: classes,
            attributes,
            "data-slot": "tabs-list",
            "data-variant": variant.as_str(),
            {children}
            TabsIndicatorPrimitive { class: indicator_classes, "data-slot": "tabs-indicator" }
        }
    }
}

/// A tab that shows the panel of the same `value`. Other attributes reach
/// the `<button>` through `attributes`.
#[component]
pub fn TabsTab(
    #[props(into)] value: String,
    #[props(default)] disabled: bool,
    #[props(into)] id: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TAB, &caller_classes]);

    rsx! {
        TabsTabPrimitive {
            value,
            disabled,
            id,
            class: classes,
            attributes,
            "data-slot": "tabs-tab",
            {children}
        }
    }
}

/// The panel a tab of the same `value` shows. Other attributes reach the
/// `<div>` through `attributes`.
#[component]
pub fn TabsPanel(
    #[props(into)] value: String,
    #[props(default)] keep_mounted: bool,
    #[props(into)] id: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[PANEL, &caller_classes]);

    rsx! {
        TabsPanelPrimitive {
            value,
            keep_mounted,
            id,
            class: classes,
            attributes,
            "data-slot": "tabs-panel",
            {children}
        }
    }
}

/// `TabsPanel`, by the other name ndekoui exports it under.
#[allow(unused_imports, reason = "an app uses one of the two names")]
pub use self::TabsPanel as TabsContent;
/// `TabsTab`, by the other name ndekoui exports it under.
#[allow(unused_imports, reason = "an app uses one of the two names")]
pub use self::TabsTab as TabsTrigger;
