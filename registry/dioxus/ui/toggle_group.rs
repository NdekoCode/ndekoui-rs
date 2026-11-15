use dioxus::prelude::*;
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::toggle::{Toggle as TogglePrimitive, use_toggle_state};
use ndekoui_dioxus::toggle_group::ToggleGroup as ToggleGroupPrimitive;
use ndekoui_dioxus::{Orientation, cn, use_prefers_reduced_motion};

use crate::components::ui::toggle::{ToggleSize, ToggleVariant, toggle_variants};

const TRAVEL_SPRING: Transition = Transition::spring(0.3, 0.0);

const NO_TRAVEL: Transition = Transition::Instant;

const INDICATOR: &str = "pointer-events-none absolute inset-0 -z-10 rounded-[inherit]";

const DEFAULT_TINT: &str = "bg-foreground/[0.07]";

const OUTLINE_TINT: &str = "bg-foreground/[0.05] dark:bg-foreground/[0.09]";

const TRAVELLING_ITEM: &str =
    "relative data-pressed:bg-transparent dark:data-pressed:bg-transparent";

const GROUP: &str = "inline-flex w-fit items-center gap-0.5 data-[orientation=vertical]:flex-col";

const TRAVELLING_GROUP: &str = "isolate";

/// What the items read of their group: its look, and the indicator that
/// travels to the pressed item.
#[derive(Clone, PartialEq)]
struct ToggleGroupStyle {
    variant: ToggleVariant,
    size: ToggleSize,
    travels: bool,
    travel: TravelGroup,
    indicator_class: Option<String>,
}

fn variant_name(variant: ToggleVariant) -> &'static str {
    match variant {
        ToggleVariant::Default => "default",
        ToggleVariant::Outline => "outline",
    }
}

fn tint_of(variant: ToggleVariant) -> &'static str {
    if variant == ToggleVariant::Outline {
        return OUTLINE_TINT;
    }
    DEFAULT_TINT
}

fn travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return NO_TRAVEL;
    }
    TRAVEL_SPRING
}

fn travelling_group_class(should_travel: bool) -> &'static str {
    if should_travel {
        return TRAVELLING_GROUP;
    }
    ""
}

/// Toggles that share one value: a layout switch, a set of filters.
#[component]
pub fn ToggleGroup(
    #[props(into)] class: Option<String>,
    #[props(default)] variant: ToggleVariant,
    #[props(default)] size: ToggleSize,
    /// Slides one shared indicator to the pressed item. For groups where one item is pressed at a time; ignored with `multiple`.
    #[props(default)]
    travel: bool,
    /// Classes of the travelling indicator, for a raised thumb instead of the flat tint.
    #[props(into)]
    indicator_class: Option<String>,
    #[props(default)] multiple: bool,
    value: Option<Vec<String>>,
    #[props(default)] default_value: Vec<String>,
    on_value_change: Option<EventHandler<Vec<String>>>,
    #[props(default)] disabled: bool,
    #[props(default = true)] loop_focus: bool,
    #[props(default)] orientation: Orientation,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let travel_group = use_travel_group();
    let is_single_press = !multiple;
    let should_travel = travel && is_single_press;
    let style = use_memo(use_reactive(
        (&variant, &size, &should_travel, &indicator_class),
        move |(variant, size, travels, indicator_class)| ToggleGroupStyle {
            variant,
            size,
            travels,
            travel: travel_group,
            indicator_class,
        },
    ));
    use_context_provider(|| style);
    let travelling_class = travelling_group_class(should_travel);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[GROUP, travelling_class, &caller_classes]);

    rsx! {
        ToggleGroupPrimitive {
            class: classes,
            multiple,
            value,
            default_value,
            on_value_change,
            disabled,
            loop_focus,
            orientation,
            attributes,
            "data-slot": "toggle-group",
            "data-variant": variant_name(variant),
            {children}
        }
    }
}

/// The look of the group the calling item belongs to, when there is one.
fn group_style() -> Option<Memo<ToggleGroupStyle>> {
    try_use_context::<Memo<ToggleGroupStyle>>()
}

fn style_now(style: Option<Memo<ToggleGroupStyle>>) -> Option<ToggleGroupStyle> {
    let style = style?;
    let current = style();
    Some(current)
}

fn group_variant(style: Option<&ToggleGroupStyle>) -> ToggleVariant {
    let Some(style) = style else {
        return ToggleVariant::Default;
    };
    style.variant
}

fn group_size(style: Option<&ToggleGroupStyle>) -> ToggleSize {
    let Some(style) = style else {
        return ToggleSize::Default;
    };
    style.size
}

fn group_travels(style: Option<&ToggleGroupStyle>) -> bool {
    let Some(style) = style else {
        return false;
    };
    style.travels
}

/// The classes an item adds to the toggle's: a travelling item leaves its
/// pressed tint to the indicator.
fn item_class_of(is_travelling: bool, class: &str) -> String {
    if is_travelling {
        return cn(&[TRAVELLING_ITEM, class]);
    }
    class.to_string()
}

#[component]
pub fn ToggleGroupItem(
    variant: Option<ToggleVariant>,
    size: Option<ToggleSize>,
    #[props(into)] class: Option<String>,
    #[props(into)] value: Option<String>,
    #[props(default)] disabled: bool,
    on_pressed_change: Option<EventHandler<bool>>,
    onclick: Option<EventHandler<MouseEvent>>,
    onmousedown: Option<EventHandler<MouseEvent>>,
    onpointerdown: Option<EventHandler<PointerEvent>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    onkeyup: Option<EventHandler<KeyboardEvent>>,
    onfocus: Option<EventHandler<FocusEvent>>,
    onblur: Option<EventHandler<FocusEvent>>,
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let style = group_style();
    let current_style = style_now(style);
    let item_variant = variant.unwrap_or(group_variant(current_style.as_ref()));
    let item_size = size.unwrap_or(group_size(current_style.as_ref()));
    let is_travelling = group_travels(current_style.as_ref());
    let variant_classes = toggle_variants(item_variant, item_size);
    let caller_classes = class.unwrap_or_default();
    let item_classes = item_class_of(is_travelling, &caller_classes);
    let classes = cn(&[&variant_classes, &item_classes]);

    rsx! {
        TogglePrimitive {
            class: classes,
            value,
            disabled,
            on_pressed_change,
            onclick,
            onmousedown,
            onpointerdown,
            onkeydown,
            onkeyup,
            onfocus,
            onblur,
            onmounted,
            attributes,
            "data-slot": "toggle-group-item",
            IndicatorSlot { style: current_style, variant: item_variant }
            {children}
        }
    }
}

/// Draws the travelling indicator in the pressed item of a travelling
/// group, before the item's own content.
#[component]
fn IndicatorSlot(style: Option<ToggleGroupStyle>, variant: ToggleVariant) -> Element {
    let toggle = use_toggle_state();
    let is_pressed = toggle.is_some_and(|state| (state.pressed)());
    let Some(style) = style else {
        return rsx! {};
    };
    let is_shown = style.travels && is_pressed;
    if !is_shown {
        return rsx! {};
    }
    rsx! {
        TravellingIndicator {
            travel: style.travel,
            variant,
            indicator_class: style.indicator_class,
        }
    }
}

#[component]
fn TravellingIndicator(
    travel: TravelGroup,
    variant: ToggleVariant,
    indicator_class: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = travel_of(should_reduce_motion());
    let indicator = use_travel(travel, transition);
    let tint = tint_of(variant);
    let extra_classes = indicator_class.unwrap_or_default();
    let classes = cn(&[INDICATOR, tint, &extra_classes]);

    rsx! {
        span {
            "data-slot": "toggle-group-indicator",
            "aria-hidden": "true",
            class: classes,
            "data-ndekoui-travel": indicator.mark(),
            onmounted: move |event| indicator.on_mounted(event),
        }
    }
}
