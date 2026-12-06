use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ChevronDownIcon, ChevronLeftIcon, ChevronRightIcon, ChevronUpIcon, CircleIcon, Icon, IconProps,
};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::tooltip::{
    Side, TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipHandle, TooltipPayload,
    TooltipProvider, TooltipTrigger, use_tooltip_handle,
};

/// One way the camera pans, with the hint its tooltip shows.
#[derive(Clone, Copy)]
struct PanDirection {
    label: &'static str,
    hint: &'static str,
    shortcut: &'static str,
    side: Side,
    icon: Icon,
    class: &'static str,
}

const PAN_UP: PanDirection = PanDirection {
    label: "Pan camera up",
    hint: "Pan up",
    shortcut: "T",
    side: Side::Top,
    icon: ChevronUpIcon,
    class: "col-start-2",
};

const PAN_LEFT: PanDirection = PanDirection {
    label: "Pan camera left",
    hint: "Pan left",
    shortcut: "L",
    side: Side::Left,
    icon: ChevronLeftIcon,
    class: "col-start-1",
};

const PAN_RIGHT: PanDirection = PanDirection {
    label: "Pan camera right",
    hint: "Pan right",
    shortcut: "R",
    side: Side::Right,
    icon: ChevronRightIcon,
    class: "",
};

const PAN_DOWN: PanDirection = PanDirection {
    label: "Pan camera down",
    hint: "Pan down",
    shortcut: "B",
    side: Side::Bottom,
    icon: ChevronDownIcon,
    class: "col-start-2",
};

/// The side the tooltip opens on: the direction's own, else the top.
fn side_of(direction: Option<PanDirection>) -> Side {
    let Some(direction) = direction else {
        return Side::Top;
    };
    direction.side
}

/// A pan button that hands its direction to the shared tooltip.
#[component]
fn PanButton(direction: PanDirection, pan_hint: TooltipHandle<PanDirection>) -> impl IntoView {
    let button_class = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    let class = cn(&[&button_class, direction.class]);
    let glyph = (direction.icon)(IconProps::builder().build());
    view! {
        <TooltipTrigger
            handle=pan_hint
            payload=TooltipPayload::new(direction)
            close_delay=TOOLTIP_GLIDE_CLOSE_DELAY
            class=class
            attr:aria-label=direction.label
        >
            {glyph}
        </TooltipTrigger>
    }
}

/// The hint and its shortcut, for the direction that opened the tooltip.
fn pan_hint_view(direction: Option<PanDirection>) -> Option<AnyView> {
    let direction = direction?;
    let view = view! {
        <span class="flex items-center gap-2">
            {direction.hint}
            <KbdGroup class="-me-1">
                <Kbd>"⌘"</Kbd>
                <Kbd>{direction.shortcut}</Kbd>
            </KbdGroup>
        </span>
    };
    Some(view.into_any())
}

/// A camera pad: one tooltip glides between the four pan buttons and opens
/// on the side each one points to.
#[component]
pub fn Tooltip07() -> impl IntoView {
    let pan_hint = use_tooltip_handle::<PanDirection>();
    let side = Signal::derive(move || side_of(pan_hint.payload()));
    view! {
        <TooltipProvider delay=0>
            <div class="inline-grid w-fit grid-cols-3 gap-1">
                <PanButton direction=PAN_UP pan_hint=pan_hint />
                <PanButton direction=PAN_LEFT pan_hint=pan_hint />
                <div class="flex items-center justify-center" aria-hidden="true">
                    <CircleIcon class="size-4 opacity-60" />
                </div>
                <PanButton direction=PAN_RIGHT pan_hint=pan_hint />
                <PanButton direction=PAN_DOWN pan_hint=pan_hint />
            </div>
            <Tooltip handle=pan_hint>
                <TooltipContent glide=true side=side>
                    {move || pan_hint_view(pan_hint.payload())}
                </TooltipContent>
            </Tooltip>
        </TooltipProvider>
    }
}
