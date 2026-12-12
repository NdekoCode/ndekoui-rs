use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, LayoutSlide, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_layout_slide, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::combobox::{ComboboxChip, ComboboxChipRemove, ItemLabel};

const CHIP_TRANSITION: Transition = Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const CHIP_EXIT_TRANSITION: Transition =
    Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const CHIP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.9),
    ..Target::NONE
};

const CHIP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: CHIP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: CHIP_HIDDEN,
    transition: CHIP_TRANSITION,
    delay: 0.0,
    exit_transition: CHIP_EXIT_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: CHIP_TRANSITION,
    delay: 0.0,
    exit_transition: CHIP_EXIT_TRANSITION,
    exit_delay: 0.0,
};

fn chip_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    CHIP_VARIANTS
}

/// The items of `values` among `items`, in the order they were chosen.
fn chosen_of(items: &[ItemLabel], values: &[String]) -> Vec<ItemLabel> {
    let mut chosen = Vec::with_capacity(values.len());
    for value in values {
        let found = items.iter().find(|item| item.value == *value);
        let Some(item) = found else {
            continue;
        };
        chosen.push(item.clone());
    }
    chosen
}

/// The chips of the chosen `values`, drawn by the `render` of a
/// `ComboboxValue` inside `ComboboxChips`. A chip scales in and out, or
/// fades under reduced motion, and the other chips slide to their new
/// places.
#[component]
pub fn MotionChips(
    /// Every item of the combobox, with its label.
    items: Vec<ItemLabel>,
    /// The chosen values, in the order they were chosen.
    values: Vec<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let chip_motion = chip_variants_of(reduce);
    let chosen = chosen_of(&items, &values);
    let layout = values.join("\n");
    let slide = use_layout_slide();
    // Measures the chips before the chips below change the page.
    slide.follow(&layout, &CHIP_TRANSITION, reduce);
    let rows = use_presence_list(
        &chosen,
        |item: &ItemLabel| item.value.clone(),
        PresenceMode::PopLayout,
    );
    let chip_rows = rows.rows();
    rsx! {
        for row in chip_rows {
            MotionChip {
                key: "{row.key}",
                item: row.item,
                presence: row.presence,
                motion: chip_motion,
                slide,
            }
        }
    }
}

/// One chosen item's chip with its remove button, entering and leaving its
/// place.
#[component]
fn MotionChip(
    item: ItemLabel,
    presence: PresenceRow,
    motion: PresenceMotion,
    slide: LayoutSlide,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let label = item.label;
    let remove_label = format!("Remove {label}");
    // The chip hands its element to the presence and to the slide through
    // one listener: only the first listener of a spread `onmounted` runs.
    let mounted = dioxus_elements::events::onmounted(move |event: MountedEvent| {
        presence.on_mounted(event.clone());
        slide.on_mounted(event);
    });
    rsx! {
        ComboboxChip {
            attributes: vec![mounted],
            aria_label: "{label}",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            "data-ndekoui-slide-item": slide.mark(),
            "{label}"
            ComboboxChipRemove { aria_label: remove_label }
        }
    }
}
