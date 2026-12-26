use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArchiveIcon, LinkIcon, PinIcon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{
    TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipHandle, TooltipPayload,
    TooltipStore, TooltipTrigger, use_tooltip_handle,
};

fn action_trigger(
    action_hint: TooltipHandle<&'static str>,
    label: &'static str,
    icon: Element,
) -> Element {
    let variant_classes = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
    let classes = cn(&[&variant_classes]);
    rsx! {
        TooltipTrigger {
            handle: TooltipStore::from(action_hint),
            payload: TooltipPayload::from(label),
            close_delay: TOOLTIP_GLIDE_CLOSE_DELAY,
            class: classes,
            aria_label: label,
            {icon}
        }
    }
}

#[component]
pub fn TooltipDemo() -> Element {
    let action_hint = use_tooltip_handle::<&'static str>();
    let label = action_hint.payload();
    rsx! {
        div { class: "flex items-center gap-1",
            {action_trigger(action_hint, "Copy link", rsx! { LinkIcon {} })}
            {action_trigger(action_hint, "Pin to sidebar", rsx! { PinIcon {} })}
            {action_trigger(action_hint, "Archive project", rsx! { ArchiveIcon {} })}
            Tooltip { handle: TooltipStore::from(action_hint),
                TooltipContent { glide: true, {label} }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        TooltipDemo {}
    }
}
