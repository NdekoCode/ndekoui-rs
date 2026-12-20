//! A block or a template full page, as
//! `app/view/_present/presentation-view.tsx` draws it: a slim bar, then the
//! item in a frame of its bare view, so its breakpoints and its full-height
//! layouts answer to the space it is given rather than to the whole window.
//!
//! ndekoui's bar ends with a menu that opens the item in an AI app builder.
//! Those builders install React items, so the menu has no counterpart here.

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ArrowLeftIcon;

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
pub fn BundlePresentPage(page: &'static BundlePage) -> impl IntoView {
    let page_title = format!("{} - ndekoui", page.title);
    document().set_title(&page_title);
    let layout = presentation_layout_of(page);
    let group_name = group_name_of(page);
    let viewport = RwSignal::new(Viewport::default());
    let frame = NodeRef::<Div>::new();
    let frame_width = use_container_width(frame, 0.0);
    let hint = use_tooltip_handle::<PreviewHint>();
    let frame_class = move || frame_class_of(layout, viewport.get());
    let stage_padding = stage_padding_of(layout);
    let stage_class = cn(&["flex min-h-0 flex-1 justify-center", stage_padding]);
    let back_name = format!("Back to {group_name}");
    let switch_label = format!("Preview width of {}", page.title);
    let frame_title = format!("{} preview", page.title);
    view! {
        <div class="bg-foreground/[0.025] flex h-dvh flex-col">
            <header class="flex h-12 shrink-0 items-center gap-2 px-2 sm:px-4">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="text-muted-foreground"
                    href=entry_anchor_path_of(page)
                    attr:aria-label=back_name
                >
                    <ArrowLeftIcon />
                    <span class="hidden sm:inline">{group_name}</span>
                </Button>
                <h1 class="min-w-0 truncate text-[13px] font-medium">{page.title}</h1>
                <div class="ms-auto flex shrink-0 items-center gap-1">
                    <ViewportSwitch viewport hint label=switch_label class="hidden sm:flex" />
                    <FrameworkSwitch is_compact=true />
                </div>
                <PreviewHintTooltip hint viewport frame_width side=Side::Bottom />
            </header>
            <main class=stage_class>
                <div node_ref=frame class=frame_class>
                    <iframe
                        src=view_path_of(page)
                        title=frame_title
                        class="bg-background block w-full flex-1"
                    ></iframe>
                </div>
            </main>
        </div>
    }
}
