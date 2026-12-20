use std::collections::HashMap;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, SpringOptions, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

/// The element `TextMorph` draws, as its `as` prop.
#[allow(dead_code, reason = "an app draws only some of the elements")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextMorphAs {
    #[default]
    P,
    Span,
}

/// How a letter looks before it enters, while it shows, and once it has
/// left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextMorphVariants {
    pub initial: Target,
    pub animate: Target,
    pub exit: Target,
}

/// A letter of the text. The second `e` of a text stays the second `e` of
/// the next one, whatever its place and its case.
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

/// The look with its opacity still fading while the rest lands at once.
fn fading_only(look: Target, transition: Transition) -> Target {
    Target {
        opacity_transition: Some(transition),
        ..look
    }
}

/// How a letter enters and leaves. Under reduced motion it only fades.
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

/// A text that turns into the next one letter by letter: the letters both
/// texts have slide to their new places, the others fade in and out. Screen
/// readers hear the whole text. Under reduced motion the letters take their
/// places at once and only fade.
#[component]
pub fn TextMorph(
    /// The text to show.
    #[props(into)]
    text: String,
    /// `Span` keeps the markup valid inside a button or a paragraph.
    #[props(default)]
    r#as: TextMorphAs,
    #[props(into)] class: Option<String>,
    #[props(into)] style: Option<String>,
    /// How a letter looks before it enters, while it shows, and once it has
    /// left.
    #[props(default = FADE)]
    variants: TextMorphVariants,
    /// How a letter enters, leaves and slides to its new place.
    #[props(default = DEFAULT_TRANSITION)]
    transition: Transition,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let characters = characters_of(&text);
    let slide = use_layout_slide();
    // Before the list pops its leaving letters, so the slide reads where
    // every letter stood.
    slide.follow(&text, &transition, reduce);
    let list = use_presence_list(&characters, id_of, PresenceMode::PopLayout);
    let motion = motion_of(variants, transition, reduce);
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[&caller_class]);
    let letters = rsx! {
        for row in list.rows() {
            Letter {
                key: "{row.key}",
                label: row.item.label,
                presence: row.presence,
                motion,
            }
        }
    };

    match r#as {
        TextMorphAs::Span => rsx! {
            span {
                class: root_class,
                "aria-label": text,
                style,
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                {letters}
            }
        },
        TextMorphAs::P => rsx! {
            p {
                class: root_class,
                "aria-label": text,
                style,
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                {letters}
            }
        },
    }
}

/// One letter, entering, at rest or leaving.
#[component]
fn Letter(label: String, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);

    rsx! {
        span {
            class: "inline-block",
            "aria-hidden": "true",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{label}"
        }
    }
}
