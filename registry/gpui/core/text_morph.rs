use std::collections::HashMap;

use gpui::Role;
use ndekoui_gpui::motion::{
    Carry, PresenceMode, PresenceMotion, PresenceRow, SlideItem, SpringOptions, Target, Transition,
    use_layout_slide, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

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

pub struct TextMorph {
    key: Key,
    text: SharedString,
    r#as: TextMorphAs,
    look: Look,
    variants: TextMorphVariants,
    transition: Transition,
}

component!(TextMorph);
ndekoui_gpui::default_new!(TextMorph);

impl TextMorph {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: SharedString::default(),
            r#as: TextMorphAs::default(),
            look: Look::new(),
            variants: FADE,
            transition: DEFAULT_TRANSITION,
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn r#as(mut self, element: TextMorphAs) -> Self {
        self.r#as = element;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn variants(mut self, variants: TextMorphVariants) -> Self {
        self.variants = variants;
        self
    }

    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = transition;
        self
    }
}

impl RenderOnce for TextMorph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let characters = characters_of(&self.text);
        let slide = use_layout_slide(window, cx);
        slide.follow(&self.text, &self.transition, should_reduce_motion);
        let list = use_presence_list(window, cx, &characters, id_of, PresenceMode::PopLayout);
        let motion = motion_of(self.variants, self.transition, should_reduce_motion);
        let mut letters = Vec::new();
        for row in list.rows() {
            let slide_item = slide.item(row.key.clone());
            let letter = Letter {
                key: Key::here().named(SharedString::from(row.key)),
                label: SharedString::from(row.item.label),
                presence: row.presence,
                motion,
                slide_item,
            };
            letters.push(letter);
        }
        let mut role = Role::Paragraph;
        if self.r#as == TextMorphAs::Span {
            role = Role::Label;
        }
        let look = Look::new().relative().flex().flex_wrap();
        div()
            .id("text-morph")
            .role(role)
            .aria_label(self.text)
            .look(cn([look, self.look]))
            .children(letters)
    }
}

struct Letter {
    key: Key,
    label: SharedString,
    presence: PresenceRow,
    motion: PresenceMotion,
    slide_item: SlideItem,
}

component!(Letter);

impl RenderOnce for Letter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let presence = use_row_presence(window, cx, self.presence, self.motion);
        div()
            .look(presence.look())
            .child(self.label)
            .carried(presence)
            .carried(self.slide_item)
    }
}
