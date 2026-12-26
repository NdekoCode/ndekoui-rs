use std::collections::HashMap;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, SpringOptions, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

const DEFAULT_TRANSITION: Transition =
    Transition::Spring(SpringOptions::physical(280.0, 18.0, 0.3));

const NO_BREAK_SPACE: &str = "\u{a0}";

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const FADE: TextMorphVariants = TextMorphVariants {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
};

#[allow(dead_code, reason = "an app draws only some of the elements")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextMorphAs {
    #[default]
    P,
    Span,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextMorphVariants {
    pub initial: Target,
    pub animate: Target,
    pub exit: Target,
}

#[derive(Clone, Debug, PartialEq)]
struct Character {
    id: String,
    label: String,
}

fn label_of(character: char) -> String {
    if character == ' ' {
        return NO_BREAK_SPACE.to_string();
    }
    character.to_string()
}

fn characters_of(text: &str) -> Vec<Character> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut characters = Vec::new();
    for character in text.chars() {
        let lower = character.to_lowercase().to_string();
        let count = counts.entry(lower.clone()).or_default();
        *count += 1;
        characters.push(Character {
            id: format!("{lower}{count}"),
            label: label_of(character),
        });
    }
    characters
}

fn id_of(character: &Character) -> String {
    character.id.clone()
}

fn label_of_id(characters: &[Character], id: &str) -> Option<String> {
    let mut characters = characters.iter();
    let character = characters.find(|character| character.id == id)?;
    Some(character.label.clone())
}

fn fading_only(look: Target, transition: Transition) -> Target {
    Target {
        opacity_transition: Some(transition),
        ..look
    }
}

fn motion_of(
    variants: TextMorphVariants,
    transition: Transition,
    should_reduce_motion: bool,
) -> PresenceMotion {
    let motion = PresenceMotion {
        initial: variants.initial,
        animate: variants.animate,
        exit: variants.exit,
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    };
    if !should_reduce_motion {
        return motion;
    }
    PresenceMotion {
        animate: fading_only(motion.animate, transition),
        exit: fading_only(motion.exit, transition),
        transition: Transition::Instant,
        exit_transition: Transition::Instant,
        ..motion
    }
}

#[component]
pub fn TextMorph(
    #[prop(into)] text: Signal<String>,
    #[prop(optional)] r#as: TextMorphAs,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] style: MaybeProp<String>,
    #[prop(default = FADE)] variants: TextMorphVariants,
    #[prop(default = DEFAULT_TRANSITION)] transition: Transition,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let characters = Memo::new(move |_| text.with(|text| characters_of(text)));
    let shown = RwSignal::new(characters.get_untracked());
    let slide = use_layout_slide();
    Effect::new(move |_| {
        let next = characters.get();
        let is_shown = shown.with_untracked(|shown| *shown == next);
        if is_shown {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(transition, reduce);
        shown.set(next);
    });
    let list = use_presence_list(shown, id_of, PresenceMode::PopLayout);
    let motion = Signal::derive(move || {
        let reduce = should_reduce_motion.get();
        motion_of(variants, transition, reduce)
    });
    let letters = view! {
        <For each=move || list.rows() key=|row| row.key.clone() let:row>
            <Letter character=row.item presence=row.presence shown=shown motion=motion />
        </For>
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[&caller_class])
    };
    let label = move || text.get();
    let root_style = move || style.get();

    match r#as {
        TextMorphAs::Span => view! {
            <span class=root_class aria-label=label style=root_style node_ref=slide.node()>
                {letters}
            </span>
        }
        .into_any(),
        TextMorphAs::P => view! {
            <p class=root_class aria-label=label style=root_style node_ref=slide.node()>
                {letters}
            </p>
        }
        .into_any(),
    }
}

#[component]
fn Letter(
    character: Character,
    presence: PresenceRow,
    shown: RwSignal<Vec<Character>>,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let label = Memo::new(move |last: Option<&String>| {
        let current = shown.with(|shown| label_of_id(shown, &character.id));
        let kept = last.unwrap_or(&character.label);
        current.unwrap_or_else(|| kept.clone())
    });

    view! {
        <span
            class="inline-block"
            aria-hidden="true"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {label}
        </span>
    }
}
