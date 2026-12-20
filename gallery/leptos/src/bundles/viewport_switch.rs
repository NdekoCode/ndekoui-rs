//! The switch that resizes a preview, and the tooltip its toolbar shares, as
//! `app/blocks/_shared/viewport-switch.tsx` draws them.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{Icon, IconProps, MonitorIcon, SmartphoneIcon, TabletIcon};
use ndekoui_leptos::tabs::TabsTab as TabsTabPrimitive;

use crate::components::ui::tabs::{TAB, Tabs, TabsList, TabsListVariant};
use crate::components::ui::tooltip::{
    Side, TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipHandle, TooltipPayload,
    TooltipTrigger, TriggerRender,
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
fn tab_of(viewport: Viewport, trigger: TriggerRender) -> AnyView {
    let TriggerRender {
        id,
        on_click,
        on_pointer_down,
        trigger_attribute,
        disabled_attribute,
        popup_open,
        children,
    } = trigger;
    let click = move |event: ev::MouseEvent| on_click.run(event);
    let pointer_down = move |event: ev::PointerEvent| on_pointer_down.run(event);
    view! {
        <TabsTabPrimitive
            value=viewport.value()
            id=id
            class=cn(&[TAB, ICON_TAB])
            on:click=click
            on:pointerdown=pointer_down
            attr:aria-label=viewport.label()
            attr:data-base-ui-tooltip-trigger=trigger_attribute
            attr:data-trigger-disabled=disabled_attribute
            attr:data-popup-open=popup_open
        >
            {children()}
        </TabsTabPrimitive>
    }
    .into_any()
}

/// A viewport's tab, which hands its name to the toolbar's tooltip.
#[component]
fn ViewportTab(viewport: Viewport, hint: TooltipHandle<PreviewHint>) -> impl IntoView {
    let render = Callback::new(move |trigger: TriggerRender| tab_of(viewport, trigger));
    let icon = viewport.icon();
    let icon_props = IconProps::builder().build();
    view! {
        <TooltipTrigger
            handle=hint
            payload=TooltipPayload::new(PreviewHint::Viewport(viewport))
            close_delay=TOOLTIP_GLIDE_CLOSE_DELAY
            render=render
        >
            {icon(icon_props)}
        </TooltipTrigger>
    }
}

#[component]
pub fn ViewportSwitch(
    viewport: RwSignal<Viewport>,
    hint: TooltipHandle<PreviewHint>,
    /// What the switch is called for screen readers.
    label: String,
    class: &'static str,
) -> impl IntoView {
    let value = Signal::derive(move || viewport.get().value().to_string());
    let change_viewport = move |value: String| {
        if let Some(next) = viewport_of(&value) {
            viewport.set(next);
        }
    };
    let tab_view_of = move |option| view! { <ViewportTab viewport=option hint /> };
    let tabs = move || {
        let tabs = VIEWPORTS.into_iter().map(tab_view_of);
        tabs.collect_view()
    };
    view! {
        <Tabs value=value on_value_change=change_viewport class=class>
            <TabsList variant=TabsListVariant::Segmented attr:aria-label=label>
                {tabs}
            </TabsList>
        </Tabs>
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
    viewport: RwSignal<Viewport>,
    frame_width: Signal<f64>,
    side: Side,
) -> impl IntoView {
    let label = move || hint.payload().map(hint_label_of);
    let detail = move || {
        let hint = hint.payload()?;
        let detail = hint_detail_of(hint, viewport.get(), frame_width.get())?;
        let shown = view! { <span class="text-muted-foreground tabular-nums">{detail}</span> };
        Some(shown)
    };
    view! {
        <Tooltip handle=hint>
            <TooltipContent glide=true side=side>
                <span class="flex items-center gap-1.5">
                    {label}
                    {detail}
                </span>
            </TooltipContent>
        </Tooltip>
    }
}
