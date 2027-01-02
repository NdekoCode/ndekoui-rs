use ndekoui_gpui::icons::{
    ChevronDownIcon, ChevronLeftIcon, ChevronRightIcon, ChevronUpIcon, CircleIcon, Icon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::tooltip::{
    Side, TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipHandle, TooltipPayload,
    TooltipProvider, TooltipStore, TooltipTrigger, use_tooltip_handle,
};

#[derive(Clone, Copy)]
struct PanDirection {
    label: &'static str,
    hint: &'static str,
    shortcut: &'static str,
    side: Side,
    icon: Icon,
    look: fn() -> Look,
}

const PAN_UP: PanDirection = PanDirection {
    label: "Pan camera up",
    hint: "Pan up",
    shortcut: "T",
    side: Side::Top,
    icon: ChevronUpIcon,
    look: || Look::new().col_start(2),
};

const PAN_LEFT: PanDirection = PanDirection {
    label: "Pan camera left",
    hint: "Pan left",
    shortcut: "L",
    side: Side::Left,
    icon: ChevronLeftIcon,
    look: || Look::new().col_start(1),
};

const PAN_RIGHT: PanDirection = PanDirection {
    label: "Pan camera right",
    hint: "Pan right",
    shortcut: "R",
    side: Side::Right,
    icon: ChevronRightIcon,
    look: || Look::new(),
};

const PAN_DOWN: PanDirection = PanDirection {
    label: "Pan camera down",
    hint: "Pan down",
    shortcut: "B",
    side: Side::Bottom,
    icon: ChevronDownIcon,
    look: || Look::new().col_start(2),
};

fn side_of(direction: Option<PanDirection>) -> Side {
    let Some(direction) = direction else {
        return Side::Top;
    };
    direction.side
}

fn pan_button(direction: PanDirection, pan_hint: TooltipHandle<PanDirection>) -> AnyElement {
    let button_look = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    let look = cn([button_look, (direction.look)()]);
    let glyph = (direction.icon).draw().into_any_element();
    TooltipTrigger::new()
        .look(look)
        .handle(TooltipStore::from(pan_hint))
        .payload(TooltipPayload::new(direction))
        .close_delay(TOOLTIP_GLIDE_CLOSE_DELAY)
        .aria_label(direction.label)
        .child(glyph)
        .into_any_element()
}

pub struct Tooltip07 {
    key: Key,
}

component!(Tooltip07);
ndekoui_gpui::default_new!(Tooltip07);

#[allow(dead_code)]
impl Tooltip07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tooltip07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pan_hint = use_tooltip_handle::<PanDirection>(window, cx);
        let shown = pan_hint.payload();
        let side = side_of(shown);
        TooltipProvider::new()
            .delay(0)
            .child(
                div()
                    .look(Look::new().grid().w_fit().grid_cols(3).gap_1())
                    .child(pan_button(PAN_UP, pan_hint))
                    .child(pan_button(PAN_LEFT, pan_hint))
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_center())
                            .data("aria-hidden", true)
                            .child(CircleIcon::new().look(Look::new().size_4().opacity(0.6))),
                    )
                    .child(pan_button(PAN_RIGHT, pan_hint))
                    .child(pan_button(PAN_DOWN, pan_hint)),
            )
            .child(Tooltip::new().handle(TooltipStore::from(pan_hint)).child(
                TooltipContent::new().glide(true).side(side).when_some(
                    shown,
                    |parent, direction| {
                        parent.child(
                            div()
                                .look(Look::new().flex().items_center().gap_2())
                                .child(direction.hint)
                                .child(
                                    KbdGroup::new()
                                        .look(Look::new().mr_neg_1())
                                        .child(Kbd::new().child("⌘"))
                                        .child(Kbd::new().child(direction.shortcut)),
                                ),
                        )
                    },
                ),
            ))
    }
}
