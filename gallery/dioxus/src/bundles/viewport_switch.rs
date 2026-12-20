//! The switch that resizes a preview, and the tooltip its toolbar shares, as
//! `app/blocks/_shared/viewport-switch.tsx` draws them.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{Icon, IconProps, MonitorIcon, SmartphoneIcon, TabletIcon};
use ndekoui_dioxus::tabs::TabsTab as TabsTabPrimitive;

use crate::components::ui::tabs::{TAB, Tabs, TabsList, TabsListVariant};
use crate::components::ui::tooltip::{
    Side, TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipHandle, TooltipPayload,
    TooltipStore, TooltipTrigger, TriggerRender,
};

/// The width a preview takes.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Viewport {
    #[default]
    Desktop,
    Tablet,
    Phone,
}

/// Every control of a preview toolbar shares one tooltip that glides between
/// them.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PreviewHint {
    Viewport(Viewport),
    Reload,
    FullPage,
}

const VIEWPORTS: [Viewport; 3] = [Viewport::Desktop, Viewport::Tablet, Viewport::Phone];

const ICON_TAB: &str = "group-data-[variant=segmented]/tabs-list:px-2";

impl Viewport {
    /// The value of the viewport's tab.
    fn value(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Tablet => "tablet",
            Self::Phone => "phone",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Desktop => "Desktop",
            Self::Tablet => "Tablet",
            Self::Phone => "Phone",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Desktop => MonitorIcon,
            Self::Tablet => TabletIcon,
            Self::Phone => SmartphoneIcon,
        }
    }

    /// What the viewport aims for; the current one shows the measured width
    /// of the frame instead.
    fn target(self) -> &'static str {
        match self {
            Self::Desktop => "Full width",
            Self::Tablet => "768 px",
            Self::Phone => "375 px",
        }
    }

    /// The width of the frame.
    pub fn width_class(self) -> &'static str {
        match self {
            Self::Desktop => "w-full",
            Self::Tablet => "w-[48rem] max-w-full",
            Self::Phone => "w-[23.4375rem] max-w-full",
        }
    }
}

fn viewport_of(value: &str) -> Option<Viewport> {
    let mut viewports = VIEWPORTS.into_iter();
    viewports.find(|viewport| viewport.value() == value)
}

/// The tab a hint trigger draws: the trigger's id becomes the tab's.
fn tab_of(viewport: Viewport, trigger: TriggerRender) -> Element {
    let TriggerRender {
        id,
        attributes,
        children,
    } = trigger;
    let tab_class = cn(&[TAB, ICON_TAB]);
    rsx! {
        TabsTabPrimitive {
            value: viewport.value(),
            id,
            class: tab_class,
            attributes,
            aria_label: viewport.label(),
            {children}
        }
    }
}

/// A viewport's tab, which hands its name to the toolbar's tooltip.
#[component]
fn ViewportTab(viewport: Viewport, hint: TooltipHandle<PreviewHint>) -> Element {
    let render = use_callback(move |trigger: TriggerRender| tab_of(viewport, trigger));
    let icon = viewport.icon();
    rsx! {
        TooltipTrigger {
            handle: TooltipStore::from(hint),
            payload: TooltipPayload::new(PreviewHint::Viewport(viewport)),
            close_delay: TOOLTIP_GLIDE_CLOSE_DELAY,
            render,
            {icon(IconProps::default())}
        }
    }
}

#[component]
pub fn ViewportSwitch(
    viewport: Signal<Viewport>,
    hint: TooltipHandle<PreviewHint>,
    /// What the switch is called for screen readers.
    label: String,
    class: &'static str,
) -> Element {
    let mut viewport = viewport;
    let value = viewport.read().value();
    let change_viewport = move |value: String| {
        if let Some(next) = viewport_of(&value) {
            viewport.set(next);
        }
    };
    rsx! {
        Tabs { value, on_value_change: change_viewport, class,
            TabsList { variant: TabsListVariant::Segmented, aria_label: label,
                for option in VIEWPORTS {
                    ViewportTab { key: "{option.value()}", viewport: option, hint }
                }
            }
        }
    }
}

fn hint_label_of(hint: PreviewHint) -> &'static str {
    match hint {
        PreviewHint::Viewport(viewport) => viewport.label(),
        PreviewHint::Reload => "Reload preview",
        PreviewHint::FullPage => "Open full page",
    }
}

/// What follows the hint's label. `frame_width` is 0 until it is measured.
fn hint_detail_of(hint: PreviewHint, current: Viewport, frame_width: f64) -> Option<String> {
    let viewport = match hint {
        PreviewHint::Viewport(viewport) => viewport,
        PreviewHint::Reload => return None,
        PreviewHint::FullPage => return Some("New tab".to_string()),
    };
    let is_current = viewport == current;
    let is_measured = frame_width > 0.0;
    if is_current && is_measured {
        let whole_width = frame_width.round();
        return Some(format!("{whole_width} px"));
    }
    Some(viewport.target().to_string())
}

/// The width of the current viewport is the live width of the frame, so it
/// follows the frame while it resizes.
#[component]
pub fn PreviewHintTooltip(
    hint: TooltipHandle<PreviewHint>,
    viewport: Viewport,
    frame_width: f64,
    side: Side,
) -> Element {
    let shown = hint.payload();
    let label = shown.map(hint_label_of);
    let detail = shown.and_then(|hint| hint_detail_of(hint, viewport, frame_width));
    rsx! {
        Tooltip { handle: TooltipStore::from(hint),
            TooltipContent { glide: true, side,
                span { class: "flex items-center gap-1.5",
                    {label}
                    if let Some(detail) = detail {
                        span { class: "text-muted-foreground tabular-nums", "{detail}" }
                    }
                }
            }
        }
    }
}
