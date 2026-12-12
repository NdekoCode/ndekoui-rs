use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, LayoutSlide, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_layout_slide, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::ui::combobox::{
    Combobox, ComboboxChip, ComboboxChipRemove, ComboboxChips, ComboboxInput, ComboboxInputGroup,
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
pub fn Input59() -> Element {
    let input_id = use_id();
    let mut tags = use_signal(initial_tags);
    let mut draft = use_signal(String::new);
    let change_tags = move |next: Vec<String>| tags.set(next);
    let change_draft = move |text: String| draft.set(text);
    let handle_key_down = move |event: KeyboardEvent| {
        let key = event.key().to_string();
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
        let typed = draft.peek().clone();
        let tag = typed.trim().to_string();
        draft.set(String::new());
        if tag.is_empty() {
            return false;
        }
        let is_known = has_tag(&tags.peek(), &tag);
        if is_known {
            return false;
        }
        tags.with_mut(|current| current.push(tag));
        false
    };
    rsx! {
        Combobox {
            id: input_id.clone(),
            multiple: true,
            open: false,
            value: tags(),
            on_value_change: change_tags,
            input_value: draft(),
            on_input_value_change: change_draft,
            div { class: "flex w-full max-w-xs flex-col gap-1.5",
                Label { r#for: "{input_id}", "Colors" }
                ComboboxInputGroup {
                    ComboboxChips { class: "relative",
                        TagChips { tags: tags() }
                        ComboboxInput {
                            "placeholder": "Add a tag",
                            onkeydown: handle_key_down,
                        }
                    }
                }
            }
        }
    }
}

/// The chips of the tags, drawn inside `ComboboxChips`. A chip scales in
/// and out, or fades under reduced motion, and the other chips slide to
/// their new places.
#[component]
fn TagChips(
    /// The tags, in the order they were added.
    tags: Vec<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let chip_motion = chip_variants_of(reduce);
    let layout = tags.join("\n");
    let slide = use_layout_slide();
    // Measures the chips before the chips below change the page.
    slide.follow(&layout, &CHIP_TRANSITION, reduce);
    let rows = use_presence_list(&tags, |tag: &String| tag.clone(), PresenceMode::PopLayout);
    let chip_rows = rows.rows();
    rsx! {
        for row in chip_rows {
            TagChip {
                key: "{row.key}",
                tag: row.item,
                presence: row.presence,
                motion: chip_motion,
                slide,
            }
        }
    }
}

/// One tag's chip with its remove button, entering and leaving its place.
#[component]
fn TagChip(
    tag: String,
    presence: PresenceRow,
    motion: PresenceMotion,
    slide: LayoutSlide,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let remove_label = format!("Remove {tag}");
    // The chip hands its element to the presence and to the slide through
    // one listener: only the first listener of a spread `onmounted` runs.
    let mounted = dioxus_elements::events::onmounted(move |event: MountedEvent| {
        presence.on_mounted(event.clone());
        slide.on_mounted(event);
    });
    rsx! {
        ComboboxChip {
            attributes: vec![mounted],
            aria_label: "{tag}",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            "data-ndekoui-slide-item": slide.mark(),
            "{tag}"
            ComboboxChipRemove { aria_label: remove_label }
        }
    }
}
