use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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
pub fn Input58() -> impl IntoView {
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let tags = RwSignal::new(initial_tags());
    let draft = RwSignal::new(String::new());
    let should_reduce_motion = use_prefers_reduced_motion();
    let tag_motion = Signal::derive(move || tag_variants_of(should_reduce_motion.get()));
    let slide = use_layout_slide();
    let drawn = RwSignal::new(tags.get_untracked());
    // Effects run after mount, and never on the server. The tags are
    // measured before the page shows the new list, then slide there.
    Effect::new(move |_| {
        let next = tags.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(LIST_TRANSITION, reduce);
        drawn.set(next);
    });
    let rows = use_presence_list(drawn, |tag: &String| tag.clone(), PresenceMode::PopLayout);
    let value = Signal::derive(move || draft.get());
    let change_draft = move |text: String| draft.set(text);
    let add_draft_tag = move |event: leptos::ev::KeyboardEvent| {
        if event.key() != "Enter" {
            return;
        }
        if event.is_composing() {
            return;
        }
        event.prevent_default();
        let tag = draft.with_untracked(|text| text.trim().to_string());
        draft.set(String::new());
        if tag.is_empty() {
            return;
        }
        let is_known = tags.with_untracked(|current| has_tag(current, &tag));
        if is_known {
            return;
        }
        tags.update(|current| current.push(tag));
    };
    let remove_tag = Callback::new(move |tag_to_remove: String| {
        tags.update(|current| current.retain(|tag| *tag != tag_to_remove));
        if let Some(element) = input_ref.get_untracked() {
            let _ = element.focus();
        }
    });
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Interests"</FieldLabel>
            <Input
                node_ref=input_ref
                attr:placeholder="Add a tag and press Enter"
                value=value
                on_value_change=change_draft
                on:keydown=add_draft_tag
            />
            <ul
                class="relative mt-1 flex flex-wrap gap-1 empty:hidden"
                aria-label="Tags"
                node_ref=slide.node()
            >
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <TagRow
                        tag=row.item
                        presence=row.presence
                        motion=tag_motion
                        on_remove=remove_tag
                    />
                </For>
            </ul>
        </Field>
    }
}

/// One tag with its remove button, entering and leaving its place.
#[component]
fn TagRow(
    tag: String,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let remove_label = format!("Remove {tag}");
    let removed = tag.clone();
    let remove = move |_| on_remove.run(removed.clone());
    view! {
        <li class="flex" style=move || presence.style() node_ref=presence.node()>
            <Chip class="h-6 gap-0.5 pe-0.5">
                {tag}
                <button
                    type="button"
                    class=REMOVE_BUTTON
                    on:click=remove
                    aria-label=remove_label
                >
                    <XIcon />
                </button>
            </Chip>
        </li>
    }
}
