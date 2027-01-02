use ndekoui_gpui::icons::{ArchiveIcon, LinkIcon, PinIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{
    TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipHandle, TooltipPayload,
    TooltipStore, TooltipTrigger, use_tooltip_handle,
};

fn action_trigger(
    action_hint: TooltipHandle<&'static str>,
    label: &'static str,
    icon: AnyElement,
) -> AnyElement {
    let variant_looks = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
    let looks = variant_looks;
    TooltipTrigger::new()
        .look(looks)
        .handle(TooltipStore::from(action_hint))
        .payload(TooltipPayload::from(label))
        .close_delay(TOOLTIP_GLIDE_CLOSE_DELAY)
        .aria_label(label)
        .child(icon)
        .into_any_element()
}

pub struct TooltipDemo {
    key: Key,
}

component!(TooltipDemo);
ndekoui_gpui::default_new!(TooltipDemo);

#[allow(dead_code)]
impl TooltipDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TooltipDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let action_hint = use_tooltip_handle::<&'static str>(window, cx);
        let label = action_hint.payload();
        div()
            .look(Look::new().flex().items_center().gap_1())
            .child(action_trigger(
                action_hint,
                "Copy link",
                LinkIcon::new().into_any_element(),
            ))
            .child(action_trigger(
                action_hint,
                "Pin to sidebar",
                PinIcon::new().into_any_element(),
            ))
            .child(action_trigger(
                action_hint,
                "Archive project",
                ArchiveIcon::new().into_any_element(),
            ))
            .child(
                Tooltip::new()
                    .handle(TooltipStore::from(action_hint))
                    .child(TooltipContent::new().glide(true).children(label)),
            )
    }
}
