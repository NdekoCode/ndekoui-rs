//! A block or a template in a frame that resizes, under its toolbar, as
//! `app/blocks/_shared/bundle-frame.tsx` draws it. The frame loads the
//! gallery again at the item's own address, once it comes near the screen,
//! so the item's breakpoints answer to the width of the frame.
//!
//! The toolbar sits between the title and the frame: the viewport switch
//! rests on the top edge of the frame it resizes, the frame keeps its height
//! so nothing under the pointer moves, and the tools stay in view with the
//! title when a link lands on the item.

use leptos::attr::loading;
use leptos::ev;
use leptos::html::{Div, Iframe};
use leptos::prelude::*;
use ndekoui_leptos::button::Button as ButtonPrimitive;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{MaximizeIcon, RefreshCwIcon};

use super::viewport_switch::{PreviewHint, PreviewHintTooltip, Viewport, ViewportSwitch};
use crate::components::review::parts::use_container_width::use_container_width;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{
    Side, TOOLTIP_GLIDE_CLOSE_DELAY, TooltipHandle, TooltipPayload, TooltipTrigger, TriggerRender,
    use_tooltip_handle,
};
use crate::site::code_dialog::CodeDialog;
use crate::site::install_command::InstallCommand;

const STAGE: &str = "bg-background hairline-ring ring-border overflow-hidden rounded-[calc(var(--radius-2xl)-0.375rem)] shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[width] duration-300 ease-(--ease-out-quint)";

const TOOL_BUTTON: &str = "text-muted-foreground";

const RELOAD_TURN: &str = "transition-[rotate] duration-[450ms] ease-(--ease-out-strong)";

fn tool_class() -> String {
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    cn(&[&look, TOOL_BUTTON])
}

/// Each press turns the icon once more; a quick second press carries the
/// turn on instead of restarting it.
#[component]
fn ReloadButton(
    title: &'static str,
    hint: TooltipHandle<PreviewHint>,
    on_reload: Callback<()>,
) -> impl IntoView {
    let turns = RwSignal::new(0_u32);
    let icon_style = move || {
        let angle = turns.get() * 360;
        format!("rotate: {angle}deg")
    };
    let reload = move |_: ev::MouseEvent| {
        turns.update(|count| *count += 1);
        on_reload.run(());
    };
    let label = format!("Reload the preview of {title}");
    view! {
        <TooltipTrigger
            handle=hint
            payload=TooltipPayload::new(PreviewHint::Reload)
            close_delay=TOOLTIP_GLIDE_CLOSE_DELAY
            class=tool_class()
            on_click=reload
            attr:aria-label=label
        >
            <RefreshCwIcon class=RELOAD_TURN attr:style=icon_style />
        </TooltipTrigger>
    }
}

/// The link a hint trigger draws, looking like the button beside it.
fn full_page_link_of(href: String, title: &'static str, trigger: TriggerRender) -> AnyView {
    let TriggerRender {
        id,
        on_click,
        on_pointer_down,
        trigger_attribute,
        disabled_attribute,
        popup_open,
        children,
    } = trigger;
    let label = format!("Open {title} full page in a new tab");
    view! {
        <ButtonPrimitive
            class=tool_class()
            href=href
            role="link"
            on_click=on_click
            on_pointer_down=on_pointer_down
            attr:id=id
            attr:aria-label=label
            attr:target="_blank"
            attr:rel="noreferrer"
            attr:data-base-ui-tooltip-trigger=trigger_attribute
            attr:data-trigger-disabled=disabled_attribute
            attr:data-popup-open=popup_open
        >
            {children()}
        </ButtonPrimitive>
    }
    .into_any()
}

#[component]
fn FullPageLink(
    href: String,
    title: &'static str,
    hint: TooltipHandle<PreviewHint>,
) -> impl IntoView {
    let render = Callback::new(move |trigger: TriggerRender| {
        let link_href = href.clone();
        full_page_link_of(link_href, title, trigger)
    });
    view! {
        <TooltipTrigger
            handle=hint
            payload=TooltipPayload::new(PreviewHint::FullPage)
            close_delay=TOOLTIP_GLIDE_CLOSE_DELAY
            render=render
        >
            <MaximizeIcon />
        </TooltipTrigger>
    }
}

fn reload_frame(preview: NodeRef<Iframe>) {
    let Some(preview) = preview.get_untracked() else {
        return;
    };
    let Some(preview_window) = preview.content_window() else {
        return;
    };
    let _ = preview_window.location().reload();
}

#[component]
pub fn BundleFrame(
    /// The address of the item alone, which the frame loads.
    src: String,
    /// The address of the item's full page.
    full_page_href: String,
    title: &'static str,
    description: &'static str,
    /// The name `cargo ndekoui add` takes.
    item_name: &'static str,
    /// The height of the frame in pixels.
    height: u32,
) -> impl IntoView {
    let viewport = RwSignal::new(Viewport::default());
    let frame = NodeRef::<Div>::new();
    let preview = NodeRef::<Iframe>::new();
    let frame_width = use_container_width(frame, 0.0);
    let hint = use_tooltip_handle::<PreviewHint>();
    let reload_preview = Callback::new(move |()| reload_frame(preview));
    let frame_class = move || cn(&[viewport.get().width_class(), STAGE]);
    let preview_style = format!("height: {height}px");
    let switch_label = format!("Preview width of {title}");
    view! {
        <div class="bg-foreground/[0.025] flex flex-col gap-1.5 rounded-2xl p-1.5">
            <div class="flex flex-col gap-0.5 px-1.5 pt-1.5 pb-1">
                <h2 class="text-sm font-semibold">{title}</h2>
                <p class="text-muted-foreground text-xs text-pretty">{description}</p>
            </div>
            <div class="@container/tile-header flex items-center gap-2">
                <div class="flex shrink-0 items-center gap-1">
                    <ViewportSwitch viewport hint label=switch_label class="hidden sm:flex" />
                    <ReloadButton title hint on_reload=reload_preview />
                    <FullPageLink href=full_page_href title hint />
                </div>
                <div class="ms-auto flex min-w-0 items-center gap-1.5">
                    <InstallCommand item_name class="hidden md:flex" />
                    <CodeDialog title item_name />
                </div>
                <PreviewHintTooltip hint viewport frame_width side=Side::Top />
            </div>
            <div class="flex justify-center">
                <div node_ref=frame class=frame_class>
                    <iframe
                        node_ref=preview
                        src=src
                        title=title
                        style=preview_style
                        class="bg-background block w-full"
                        {..loading("lazy")}
                    ></iframe>
                </div>
            </div>
        </div>
    }
}
