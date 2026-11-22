//! The tooltip demo, as `app/kit/_demos/overlays-live.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArchiveIcon, LinkIcon, PinIcon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{
    TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipHandle, TooltipTrigger,
    use_tooltip_handle,
};

/// One action of the toolbar, whose label the shared tooltip shows.
fn action_trigger(
    action_hint: TooltipHandle<&'static str>,
    label: &'static str,
    icon: AnyView,
) -> impl IntoView {
    let variant_classes = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
    let classes = cn(&[&variant_classes]);
    view! {
        <TooltipTrigger
            handle=action_hint
            payload=label
            close_delay=TOOLTIP_GLIDE_CLOSE_DELAY
            class=classes
            attr:aria-label=label
        >
            {icon}
        </TooltipTrigger>
    }
}

/// Three icon buttons sharing one tooltip, which glides from one to the
/// next with its label.
#[component]
pub fn TooltipDemo() -> impl IntoView {
    let action_hint = use_tooltip_handle::<&'static str>();
    let label = move || action_hint.payload();
    view! {
        <div class="flex items-center gap-1">
            {action_trigger(action_hint, "Copy link", view! { <LinkIcon /> }.into_any())}
            {action_trigger(action_hint, "Pin to sidebar", view! { <PinIcon /> }.into_any())}
            {action_trigger(action_hint, "Archive project", view! { <ArchiveIcon /> }.into_any())}
            <Tooltip handle=action_hint>
                <TooltipContent glide=true>{label}</TooltipContent>
            </Tooltip>
        </div>
    }
}

/// The demo, as the catalogue draws it.
pub fn render() -> AnyView {
    view! { <TooltipDemo /> }.into_any()
}
