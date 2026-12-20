//! A block or a template full page, as
//! `app/view/_present/presentation-view.tsx` draws it: a slim bar, then the
//! item in a frame of its bare view, so its breakpoints and its full-height
//! layouts answer to the space it is given rather than to the whole window.
//!
//! ndekoui's bar ends with a menu that opens the item in an AI app builder.
//! Those builders install React items, so the menu has no counterpart here.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ArrowLeftIcon;

use super::presentation_layout::{PresentationLayout, presentation_layout_of};
use super::viewport_switch::{PreviewHint, PreviewHintTooltip, Viewport, ViewportSwitch};
use crate::bundle_pages::{BundlePage, entry_anchor_path_of, group_of, view_path_of};
use crate::components::review::parts::use_container_width::use_container_width;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::tooltip::{Side, use_tooltip_handle};
use crate::site::framework_switch::FrameworkSwitch;

/// The room around the frame.
fn stage_padding_of(layout: PresentationLayout) -> &'static str {
    match layout {
        PresentationLayout::Contained => "p-4 sm:p-8 lg:p-12",
        PresentationLayout::Wide => "py-4 sm:py-8 lg:py-12",
        PresentationLayout::Bleed => "",
    }
}

const FRAME: &str = "bg-background hairline-ring ring-border flex flex-col overflow-hidden transition-[width,border-radius] duration-300 ease-(--ease-out-quint)";

const RAISED_FRAME: &str = "rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// A full-width frame keeps square corners against the window edges; once a
/// marketing section is narrowed to a tablet or a phone it stands on the
/// stage like an application block.
fn frame_shape_of(layout: PresentationLayout, viewport: Viewport) -> String {
    if layout == PresentationLayout::Contained {
        return cn(&["max-w-[80rem]", RAISED_FRAME]);
    }
    let is_wide = layout == PresentationLayout::Wide;
    let is_narrowed = viewport != Viewport::Desktop;
    if is_wide && is_narrowed {
        return RAISED_FRAME.to_string();
    }
    "rounded-none".to_string()
}

fn frame_class_of(layout: PresentationLayout, viewport: Viewport) -> String {
    let shape = frame_shape_of(layout, viewport);
    cn(&[FRAME, &shape, viewport.width_class()])
}

/// The name of the item's group, which the link back shows.
fn group_name_of(page: &BundlePage) -> &'static str {
    let group = group_of(page.kind, page.group);
    group.map_or(page.group, |group| group.name)
}

#[component]
pub fn BundlePresentPage(page: &'static BundlePage) -> Element {
    let layout = presentation_layout_of(page);
    let group_name = group_name_of(page);
    let viewport = use_signal(Viewport::default);
    let frame = use_container_width(0.0);
    let hint = use_tooltip_handle::<PreviewHint>();
    let shown_viewport = viewport();
    let frame_class = frame_class_of(layout, shown_viewport);
    let stage_padding = stage_padding_of(layout);
    let stage_class = cn(&["flex min-h-0 flex-1 justify-center", stage_padding]);
    let title = page.title;
    rsx! {
        document::Title { "{title} - ndekoui" }
        div { class: "bg-foreground/[0.025] flex h-dvh flex-col",
            header { class: "flex h-12 shrink-0 items-center gap-2 px-2 sm:px-4",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    class: "text-muted-foreground",
                    href: entry_anchor_path_of(page),
                    aria_label: "Back to {group_name}",
                    ArrowLeftIcon {}
                    span { class: "hidden sm:inline", "{group_name}" }
                }
                h1 { class: "min-w-0 truncate text-[13px] font-medium", "{title}" }
                div { class: "ms-auto flex shrink-0 items-center gap-1",
                    ViewportSwitch {
                        viewport,
                        hint,
                        label: "Preview width of {title}",
                        class: "hidden sm:flex",
                    }
                    FrameworkSwitch { is_compact: true }
                }
                PreviewHintTooltip {
                    hint,
                    viewport: shown_viewport,
                    frame_width: frame.width(),
                    side: Side::Bottom,
                }
            }
            main { class: "{stage_class}",
                div {
                    "data-ndekoui-width": frame.mark(),
                    onmounted: move |event| frame.on_mounted(event),
                    class: "{frame_class}",
                    iframe {
                        src: view_path_of(page),
                        title: "{title} preview",
                        class: "bg-background block w-full flex-1",
                    }
                }
            }
        }
    }
}
