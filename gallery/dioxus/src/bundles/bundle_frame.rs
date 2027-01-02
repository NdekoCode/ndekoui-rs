use dioxus::prelude::*;
use ndekoui_dioxus::button::Button as ButtonPrimitive;
use ndekoui_dioxus::icons::{MaximizeIcon, RefreshCwIcon};
use ndekoui_dioxus::{cn, use_id};

use super::viewport_switch::{PreviewHint, PreviewHintTooltip, Viewport, ViewportSwitch};
use crate::components::review::parts::use_container_width::use_container_width;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{
    Side, TOOLTIP_GLIDE_CLOSE_DELAY, TooltipHandle, TooltipPayload, TooltipStore, TooltipTrigger,
    TriggerRender, use_tooltip_handle,
};
use crate::site::code_dialog::CodeDialog;
use crate::site::install_command::InstallCommand;
use crate::site::preview_note::{PreviewNote, use_preview};
use crate::site::tray_style::{TRAY, TRAY_CORNERS};

const STAGE: &str = "bg-background overflow-hidden shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[width] duration-300 ease-(--ease-out-quint)";

const TOOL_BUTTON: &str = "text-muted-foreground";

const RELOAD_TURN: &str = "transition-[rotate] duration-[450ms] ease-(--ease-out-strong)";

fn tool_class() -> String {
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    cn(&[&look, TOOL_BUTTON])
}

const RELOAD_FRAME: &str = r#"
const frameId = await dioxus.recv();
const frame = document.getElementById(frameId);
frame?.contentWindow?.location.reload();
"#;

#[component]
fn ReloadButton(
    title: &'static str,
    hint: TooltipHandle<PreviewHint>,
    on_reload: EventHandler<()>,
) -> Element {
    let mut turns = use_signal(|| 0_u32);
    let angle = turns() * 360;
    let reload = move |_: MouseEvent| {
        turns += 1;
        on_reload.call(());
    };
    rsx! {
        TooltipTrigger {
            handle: TooltipStore::from(hint),
            payload: TooltipPayload::new(PreviewHint::Reload),
            close_delay: TOOLTIP_GLIDE_CLOSE_DELAY,
            class: tool_class(),
            onclick: reload,
            aria_label: "Reload the preview of {title}",
            RefreshCwIcon { class: RELOAD_TURN, style: "rotate: {angle}deg" }
        }
    }
}

fn full_page_link_of(href: String, title: &'static str, trigger: TriggerRender) -> Element {
    let TriggerRender {
        id,
        attributes,
        children,
    } = trigger;
    rsx! {
        ButtonPrimitive {
            class: tool_class(),
            href,
            role: "link",
            id,
            attributes,
            aria_label: "Open {title} full page in a new tab",
            "target": "_blank",
            "rel": "noreferrer",
            {children}
        }
    }
}

#[component]
fn FullPageLink(href: String, title: &'static str, hint: TooltipHandle<PreviewHint>) -> Element {
    let render = use_callback(move |trigger: TriggerRender| {
        let link_href = href.clone();
        full_page_link_of(link_href, title, trigger)
    });
    rsx! {
        TooltipTrigger {
            handle: TooltipStore::from(hint),
            payload: TooltipPayload::new(PreviewHint::FullPage),
            close_delay: TOOLTIP_GLIDE_CLOSE_DELAY,
            render,
            MaximizeIcon {}
        }
    }
}

#[component]
pub fn BundleFrame(
    src: String,
    full_page_href: String,
    title: &'static str,
    description: &'static str,
    item_name: &'static str,
    height: u32,
) -> Element {
    let viewport = use_signal(Viewport::default);
    let frame = use_container_width(0.0);
    let preview_id = use_id();
    let hint = use_tooltip_handle::<PreviewHint>();
    let frame_id = preview_id.clone();
    let reload_preview = move |()| {
        let reload = document::eval(RELOAD_FRAME);
        let _ = reload.send(frame_id.clone());
    };
    let preview = use_preview(item_name);
    let address = preview.gpui_page().unwrap_or(src);
    let shown_viewport = viewport();
    let frame_class = cn(&[TRAY_CORNERS, STAGE, shown_viewport.width_class()]);
    rsx! {
        div { class: cn(&[TRAY, "flex flex-col gap-1.5"]),
            div { class: "flex flex-col gap-0.5 px-3.5 pt-2 pb-1",
                h2 { class: "text-sm font-semibold", "{title}" }
                p { class: "text-muted-foreground text-xs text-pretty", "{description}" }
            }
            div { class: "@container/tile-header flex items-center gap-2 px-1.5",
                div { class: "flex shrink-0 items-center gap-1",
                    ViewportSwitch {
                        viewport,
                        hint,
                        label: "Preview width of {title}",
                        class: "hidden sm:flex",
                    }
                    ReloadButton { title, hint, on_reload: reload_preview }
                    FullPageLink { href: full_page_href, title, hint }
                }
                div { class: "ms-auto flex min-w-0 items-center gap-1.5",
                    InstallCommand { item_name, class: "hidden md:flex" }
                    CodeDialog { title, item_name }
                }
                PreviewHintTooltip {
                    hint,
                    viewport: shown_viewport,
                    frame_width: frame.width(),
                    side: Side::Top,
                }
            }
            div { class: "flex justify-center",
                div {
                    "data-ndekoui-width": frame.mark(),
                    onmounted: move |event| frame.on_mounted(event),
                    class: "{frame_class}",
                    iframe {
                        id: "{preview_id}",
                        "loading": "lazy",
                        src: address,
                        title,
                        style: "height: {height}px",
                        class: "bg-background block w-full",
                    }
                }
            }
            PreviewNote {
                note: preview.note(),
                class: "px-3.5 pt-1 pb-1.5 text-xs text-pretty",
            }
        }
    }
}
