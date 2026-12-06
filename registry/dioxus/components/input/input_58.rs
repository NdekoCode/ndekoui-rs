use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::chip::Chip;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const INITIAL_TAGS: [&str; 3] = ["Sport", "Coding", "Travel"];

const LIST_TRANSITION: Transition = Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const EXIT_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const TAG_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.8),
    ..Target::NONE
};

const TAG_VARIANTS: PresenceMotion = PresenceMotion {
    initial: TAG_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: TAG_HIDDEN,
    transition: LIST_TRANSITION,
    delay: 0.0,
    exit_transition: EXIT_TRANSITION,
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
    transition: LIST_TRANSITION,
    delay: 0.0,
    exit_transition: EXIT_TRANSITION,
    exit_delay: 0.0,
};

const REMOVE_BUTTON: &str = "focus-visible:ring-ring/50 flex size-5 cursor-pointer items-center justify-center rounded-[5px] opacity-70 transition-opacity outline-none hover:opacity-100 focus-visible:opacity-100 focus-visible:ring-2";

fn tag_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    TAG_VARIANTS
}

/// Whether `tags` holds `candidate`, whatever its case.
fn has_tag(tags: &[String], candidate: &str) -> bool {
    let normalized = candidate.to_lowercase();
    tags.iter().any(|tag| tag.to_lowercase() == normalized)
}

fn initial_tags() -> Vec<String> {
    INITIAL_TAGS.map(String::from).to_vec()
}

/// Tags typed into a field, each removed by its own button. The other tags
/// slide to close the gap.
#[component]
pub fn Input58() -> Element {
    let mut input_ref = use_signal(|| None::<Rc<MountedData>>);
    let mut tags = use_signal(initial_tags);
    let mut draft = use_signal(String::new);
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let tag_motion = tag_variants_of(reduce);
    let current = tags();
    let layout = current.join("\n");
    let slide = use_layout_slide();
    // Measures the tags before the list below changes the page.
    slide.follow(&layout, &LIST_TRANSITION, reduce);
    let rows = use_presence_list(
        &current,
        |tag: &String| tag.clone(),
        PresenceMode::PopLayout,
    );
    let tag_rows = rows.rows();
    let change_draft = move |text: String| draft.set(text);
    let add_draft_tag = move |event: KeyboardEvent| {
        if event.key().to_string() != "Enter" {
            return;
        }
        if event.is_composing() {
            return;
        }
        event.prevent_default();
        let typed = draft.peek().clone();
        let tag = typed.trim().to_string();
        draft.set(String::new());
        if tag.is_empty() {
            return;
        }
        let is_known = has_tag(&tags.peek(), &tag);
        if is_known {
            return;
        }
        tags.with_mut(|current| current.push(tag));
    };
    let remove_tag = move |tag_to_remove: String| {
        tags.with_mut(|current| current.retain(|tag| *tag != tag_to_remove));
        if let Some(element) = input_ref() {
            spawn(async move {
                let _ = element.set_focus(true).await;
            });
        }
    };
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Interests" }
            Input {
                placeholder: "Add a tag and press Enter",
                value: "{draft()}",
                on_value_change: change_draft,
                onkeydown: add_draft_tag,
                onmounted: move |event: MountedEvent| input_ref.set(Some(event.data())),
            }
            ul {
                class: "relative mt-1 flex flex-wrap gap-1 empty:hidden",
                aria_label: "Tags",
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                for row in tag_rows {
                    TagRow {
                        key: "{row.key}",
                        tag: row.item,
                        presence: row.presence,
                        motion: tag_motion,
                        on_remove: remove_tag,
                    }
                }
            }
        }
    }
}

/// One tag with its remove button, entering and leaving its place.
#[component]
fn TagRow(
    tag: String,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let remove_label = format!("Remove {tag}");
    let removed = tag.clone();
    rsx! {
        li {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Chip { class: "h-6 gap-0.5 pe-0.5",
                "{tag}"
                button {
                    r#type: "button",
                    class: REMOVE_BUTTON,
                    onclick: move |_| on_remove.call(removed.clone()),
                    aria_label: remove_label,
                    XIcon {}
                }
            }
        }
    }
}
