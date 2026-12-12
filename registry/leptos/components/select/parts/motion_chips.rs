use leptos::prelude::*;
use leptos::tachys::html::node_ref::NodeRefContainer;
use ndekoui_leptos::motion::{
    BothNodes, CubicBezier, LayoutSlide, PresenceMode, PresenceMotion, PresenceRow, Target,
    Transition, use_layout_slide, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

/// The chips of the chosen `values`, drawn inside `ComboboxChips`. A chip
/// scales in and out, or fades under reduced motion, and the other chips
/// slide to their new places.
#[component]
pub fn MotionChips(
    /// Every item of the combobox, with its label.
    items: Vec<ItemLabel>,
    /// The chosen values, in the order they were chosen.
    #[prop(into)]
    values: Signal<Vec<String>>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let chip_motion = Signal::derive(move || chip_variants_of(should_reduce_motion.get()));
    let chosen = Memo::new(move |_| values.with(|current| chosen_of(&items, current)));
    let slide = use_layout_slide();
    let drawn = RwSignal::new(chosen.get_untracked());
    // Effects run after mount, and never on the server. The chips are
    // measured before the page shows the new ones, then slide there.
    Effect::new(move |_| {
        let next = chosen.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(CHIP_TRANSITION, reduce);
        drawn.set(next);
    });
    let rows = use_presence_list(
        drawn,
        |item: &ItemLabel| item.value.clone(),
        PresenceMode::PopLayout,
    );
    view! {
        <For each=move || rows.rows() key=|row| row.key.clone() let:row>
            <MotionChip item=row.item presence=row.presence motion=chip_motion slide=slide />
        </For>
    }
}

/// One chosen item's chip with its remove button, entering and leaving its
/// place.
#[component]
fn MotionChip(
    item: ItemLabel,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    slide: LayoutSlide,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let node = NodeRef::<leptos::html::Div>::new();
    // Effects run after mount, and never on the server. The chip's element
    // moves with its presence and slides with the other chips.
    Effect::new(move |_| {
        let Some(element) = node.get() else {
            return;
        };
        let nodes = BothNodes(slide.item(), presence.node());
        NodeRefContainer::<leptos::html::Div>::load(nodes, &element);
    });
    let label = item.label;
    let chip_label = label.clone();
    let remove_label = format!("Remove {label}");
    view! {
        <ComboboxChip
            node_ref=node
            attr:aria-label=chip_label
            attr:style=move || presence.style()
        >
            {label.clone()}
            <ComboboxChipRemove attr:aria-label=remove_label.clone() />
        </ComboboxChip>
    }
}
