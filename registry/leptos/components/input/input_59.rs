use leptos::prelude::*;
use leptos::tachys::html::node_ref::NodeRefContainer;
use ndekoui_leptos::motion::{
    BothNodes, CubicBezier, LayoutSlide, PresenceMode, PresenceMotion, PresenceRow, Target,
    Transition, use_layout_slide, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::ui::combobox::{
    Combobox, ComboboxChip, ComboboxChipRemove, ComboboxChips, ComboboxInput, ComboboxInputGroup,
    ItemLabel,
};
use crate::components::ui::label::Label;

const INITIAL_TAGS: [&str; 1] = ["Red"];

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

/// Whether `tags` holds `candidate`, whatever its case.
fn has_tag(tags: &[String], candidate: &str) -> bool {
    let normalized = candidate.to_lowercase();
    tags.iter().any(|tag| tag.to_lowercase() == normalized)
}

fn initial_tags() -> Vec<String> {
    INITIAL_TAGS.map(String::from).to_vec()
}

/// Tags typed into a combobox field and drawn as chips before the input.
/// Enter adds the typed tag unless it is empty or already there, Escape
/// clears the draft. A chip scales in and out, and the others slide to
/// close the gap.
#[component]
pub fn Input59() -> impl IntoView {
    let input_id = use_id();
    // The label takes its own copy of the id.
    let label_for = input_id.clone();
    let tags = RwSignal::new(initial_tags());
    let draft = RwSignal::new(String::new());
    let no_items: Vec<ItemLabel> = Vec::new();
    let change_tags = move |next: Vec<String>| tags.set(next);
    let change_draft = move |text: String| draft.set(text);
    let handle_key_down = Callback::new(move |event: leptos::ev::KeyboardEvent| {
        let key = event.key();
        if key == "Escape" {
            draft.set(String::new());
            return true;
        }
        if key != "Enter" {
            return false;
        }
        if event.is_composing() {
            return false;
        }
        event.prevent_default();
        let tag = draft.with_untracked(|text| text.trim().to_string());
        draft.set(String::new());
        if tag.is_empty() {
            return false;
        }
        let is_known = tags.with_untracked(|current| has_tag(current, &tag));
        if is_known {
            return false;
        }
        tags.update(|current| current.push(tag));
        false
    });
    view! {
        <Combobox
            items=no_items
            multiple=true
            open=false
            value=tags
            on_value_change=change_tags
            input_value=draft
            on_input_value_change=change_draft
            id=input_id
        >
            <div class="flex w-full max-w-xs flex-col gap-1.5">
                <Label attr:r#for=label_for>"Colors"</Label>
                <ComboboxInputGroup>
                    <ComboboxChips class="relative">
                        <TagChips tags=tags />
                        <ComboboxInput attr:placeholder="Add a tag" on_key_down=handle_key_down />
                    </ComboboxChips>
                </ComboboxInputGroup>
            </div>
        </Combobox>
    }
}

/// The chips of the tags, drawn inside `ComboboxChips`. A chip scales in
/// and out, or fades under reduced motion, and the other chips slide to
/// their new places.
#[component]
fn TagChips(
    /// The tags, in the order they were added.
    #[prop(into)]
    tags: Signal<Vec<String>>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let chip_motion = Signal::derive(move || chip_variants_of(should_reduce_motion.get()));
    let slide = use_layout_slide();
    let drawn = RwSignal::new(tags.get_untracked());
    // Effects run after mount, and never on the server. The chips are
    // measured before the page shows the new ones, then slide there.
    Effect::new(move |_| {
        let next = tags.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(CHIP_TRANSITION, reduce);
        drawn.set(next);
    });
    let rows = use_presence_list(drawn, |tag: &String| tag.clone(), PresenceMode::PopLayout);
    view! {
        <For each=move || rows.rows() key=|row| row.key.clone() let:row>
            <TagChip tag=row.item presence=row.presence motion=chip_motion slide=slide />
        </For>
    }
}

/// One tag's chip with its remove button, entering and leaving its place.
#[component]
fn TagChip(
    tag: String,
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
    let chip_label = tag.clone();
    let remove_label = format!("Remove {tag}");
    view! {
        <ComboboxChip
            node_ref=node
            attr:aria-label=chip_label
            attr:style=move || presence.style()
        >
            {tag.clone()}
            <ComboboxChipRemove attr:aria-label=remove_label.clone() />
        </ComboboxChip>
    }
}
