use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::toggle::{Toggle as TogglePrimitive, use_toggle_state};
use ndekoui_leptos::toggle_group::ToggleGroup as ToggleGroupPrimitive;
use ndekoui_leptos::{Orientation, cn, use_prefers_reduced_motion};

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
#[derive(Clone, Copy)]
struct ToggleGroupStyle {
    variant: Signal<ToggleVariant>,
    size: Signal<ToggleSize>,
    travels: Signal<bool>,
    travel: TravelGroup,
    indicator_class: MaybeProp<String>,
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
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: Signal<ToggleVariant>,
    #[prop(into, optional)] size: Signal<ToggleSize>,
    /// Slides one shared indicator to the pressed item. For groups where one item is pressed at a time; ignored with `multiple`.
    #[prop(optional)]
    travel: bool,
    /// Classes of the travelling indicator, for a raised thumb instead of the flat tint.
    #[prop(into, optional)]
    indicator_class: MaybeProp<String>,
    #[prop(into, optional)] multiple: Signal<bool>,
    #[prop(into, optional)] value: MaybeProp<Vec<String>>,
    #[prop(optional)] default_value: Vec<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<Vec<String>>>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(default = true)] loop_focus: bool,
    #[prop(into, optional)] orientation: Signal<Orientation>,
    children: Children,
) -> impl IntoView {
    let travel_group = use_travel_group();
    let should_travel = Signal::derive(move || {
        let is_single_press = !multiple.get();
        travel && is_single_press
    });
    let classes = Signal::derive(move || {
        let travelling_class = travelling_group_class(should_travel.get());
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[GROUP, travelling_class, &caller_classes])
    });
    let variant_value = move || {
        let current = variant.get();
        variant_name(current)
    };
    let style = ToggleGroupStyle {
        variant,
        size,
        travels: should_travel,
        travel: travel_group,
        indicator_class,
    };

    view! {
        <ToggleGroupPrimitive
            class=classes
            multiple=multiple
            value=value
            default_value=default_value
            nostrip:on_value_change=on_value_change
            disabled=disabled
            loop_focus=loop_focus
            orientation=orientation
            attr:data-slot="toggle-group"
            attr:data-variant=variant_value
        >
            <Provider value=style>{children()}</Provider>
        </ToggleGroupPrimitive>
    }
}

/// The group's look, or a toggle's own look outside a group.
fn group_style() -> Option<ToggleGroupStyle> {
    use_context::<ToggleGroupStyle>()
}

fn group_variant(style: Option<ToggleGroupStyle>) -> ToggleVariant {
    let Some(style) = style else {
        return ToggleVariant::Default;
    };
    style.variant.get()
}

fn group_size(style: Option<ToggleGroupStyle>) -> ToggleSize {
    let Some(style) = style else {
        return ToggleSize::Default;
    };
    style.size.get()
}

fn group_travels(style: Option<ToggleGroupStyle>) -> bool {
    let Some(style) = style else {
        return false;
    };
    style.travels.get()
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
    #[prop(into, optional)] variant: MaybeProp<ToggleVariant>,
    #[prop(into, optional)] size: MaybeProp<ToggleSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] on_pressed_change: Option<Callback<bool>>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
    #[prop(into, optional)] on_mouse_down: Option<Callback<ev::MouseEvent>>,
    #[prop(into, optional)] on_pointer_down: Option<Callback<ev::PointerEvent>>,
    #[prop(into, optional)] on_key_down: Option<Callback<ev::KeyboardEvent>>,
    #[prop(into, optional)] on_key_up: Option<Callback<ev::KeyboardEvent>>,
    children: Children,
) -> impl IntoView {
    let style = group_style();
    let item_variant = Signal::derive(move || {
        let own = variant.get();
        own.unwrap_or_else(|| group_variant(style))
    });
    let item_size = Signal::derive(move || {
        let own = size.get();
        own.unwrap_or_else(|| group_size(style))
    });
    let is_travelling = Signal::derive(move || group_travels(style));
    let classes = Signal::derive(move || {
        let variant_classes = toggle_variants(item_variant.get(), item_size.get());
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        let item_classes = item_class_of(is_travelling.get(), &caller_classes);
        cn(&[&variant_classes, &item_classes])
    });

    view! {
        <TogglePrimitive
            class=classes
            value=value
            disabled=disabled
            nostrip:on_pressed_change=on_pressed_change
            nostrip:on_click=on_click
            nostrip:on_mouse_down=on_mouse_down
            nostrip:on_pointer_down=on_pointer_down
            nostrip:on_key_down=on_key_down
            nostrip:on_key_up=on_key_up
            attr:data-slot="toggle-group-item"
        >
            <IndicatorSlot style=style variant=item_variant is_travelling=is_travelling />
            {children()}
        </TogglePrimitive>
    }
}

/// Draws the travelling indicator in the pressed item of a travelling
/// group, before the item's own content.
#[component]
fn IndicatorSlot(
    style: Option<ToggleGroupStyle>,
    variant: Signal<ToggleVariant>,
    is_travelling: Signal<bool>,
) -> impl IntoView {
    let toggle = use_toggle_state();
    let shows = move || {
        let is_pressed = toggle.is_some_and(|state| state.pressed.get());
        let travels = is_travelling.get();
        travels && is_pressed
    };
    move || {
        let style = style?;
        let is_shown = shows();
        is_shown.then(|| {
            view! {
                <TravellingIndicator
                    travel=style.travel
                    variant=variant
                    indicator_class=style.indicator_class
                />
            }
        })
    }
}

#[component]
fn TravellingIndicator(
    travel: TravelGroup,
    variant: Signal<ToggleVariant>,
    indicator_class: MaybeProp<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || travel_of(should_reduce_motion.get()));
    let indicator = use_travel(travel, transition);
    let classes = move || {
        let tint = tint_of(variant.get());
        let extra_class = indicator_class.get();
        let extra_classes = extra_class.unwrap_or_default();
        cn(&[INDICATOR, tint, &extra_classes])
    };

    view! {
        <span
            node_ref=indicator.node()
            data-slot="toggle-group-indicator"
            aria-hidden="true"
            class=classes
        ></span>
    }
}
