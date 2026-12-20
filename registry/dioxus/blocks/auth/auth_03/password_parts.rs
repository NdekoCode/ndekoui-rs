use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::character_limit::js_length;
use ndekoui_dioxus::icons::{CheckIcon, CircleIcon, EyeIcon, EyeOffIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{DescriptionElement, Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;

use super::auth_kit::ErrorPresence;

const PASSWORD_MIN_LENGTH: usize = 10;

const PERSONAL_WORD_MIN_LENGTH: usize = 3;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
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
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const RULE: &str = "flex items-center gap-2 transition-colors duration-150";

/// One rule of the password, met or not.
#[derive(Clone, PartialEq)]
pub struct PasswordRule {
    pub id: &'static str,
    pub label: String,
    pub is_met: bool,
}

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn is_telling_word(word: &str) -> bool {
    let length = js_length(word);
    length >= PERSONAL_WORD_MIN_LENGTH
}

/// Words that would make the password easy to guess: parts of the name and
/// of the email.
pub fn personal_words_of(name: &str, email: &str) -> Vec<String> {
    let lowered_name = name.to_lowercase();
    let lowered_email = email.to_lowercase();
    let mut email_parts = lowered_email.split('@');
    let local_part = email_parts.next().unwrap_or_default();
    let name_parts = lowered_name.split_whitespace();
    let words = name_parts.chain([local_part]);
    let telling_words = words.filter(|word| is_telling_word(word));
    telling_words.map(str::to_string).collect()
}

pub fn rules_of(password: &str, personal_words: &[String]) -> Vec<PasswordRule> {
    let lowered = password.to_lowercase();
    let length = js_length(password);
    let has_password = length > 0;
    let is_long_enough = length >= PASSWORD_MIN_LENGTH;
    let has_digit = password.chars().any(|character| character.is_ascii_digit());
    let has_uppercase = password.chars().any(char::is_uppercase);
    let has_lowercase = password.chars().any(char::is_lowercase);
    let has_both_cases = has_uppercase && has_lowercase;
    let uses_personal_word = personal_words
        .iter()
        .any(|word| lowered.contains(word.as_str()));
    let is_impersonal = has_password && !uses_personal_word;
    vec![
        PasswordRule {
            id: "length",
            label: format!("At least {PASSWORD_MIN_LENGTH} characters"),
            is_met: is_long_enough,
        },
        PasswordRule {
            id: "digit",
            label: "One number".to_string(),
            is_met: has_digit,
        },
        PasswordRule {
            id: "cases",
            label: "Upper and lower case letters".to_string(),
            is_met: has_both_cases,
        },
        PasswordRule {
            id: "personal",
            label: "Not your name or email".to_string(),
            is_met: is_impersonal,
        },
    ]
}

pub fn are_rules_met(rules: &[PasswordRule]) -> bool {
    rules.iter().all(|rule| rule.is_met)
}

fn met_count_label_of(rules: &[PasswordRule]) -> String {
    let met_rules = rules.iter().filter(|rule| rule.is_met);
    let met_count = met_rules.count();
    let rule_count = rules.len();
    format!("{met_count} of {rule_count} password rules met")
}

fn rule_ink_of(is_met: bool) -> &'static str {
    if is_met {
        return "text-foreground";
    }
    ""
}

fn rule_class_of(is_met: bool) -> String {
    let ink = rule_ink_of(is_met);
    cn(&[RULE, ink])
}

fn rule_glyph_of(is_met: bool) -> Element {
    if is_met {
        return rsx! {
            span { class: "bg-success/15 text-success-foreground flex size-4 items-center justify-center rounded-full",
                CheckIcon { stroke_width: 2.5, class: "size-2.5" }
            }
        };
    }
    rsx! {
        CircleIcon { class: "text-muted-foreground/60 size-3.5" }
    }
}

fn input_type_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "text";
    }
    "password"
}

fn reveal_label_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "Hide password";
    }
    "Show password"
}

fn reveal_glyph_of(is_revealed: bool) -> Element {
    if is_revealed {
        return rsx! {
            EyeOffIcon {}
        };
    }
    rsx! {
        EyeIcon {}
    }
}

fn focus_node(node: Rc<MountedData>) {
    spawn(async move {
        let _ = node.set_focus(true).await;
    });
}

/// One value of a swap, entering and leaving its place.
#[component]
fn SwapRow(
    class: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
    children: Element,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {children}
        }
    }
}

/// The rule's mark: a circle, swapped for a check once the rule is met.
#[component]
fn RuleMark(is_met: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = swap_variants_of(should_reduce_motion());
    let marks = use_swap(&is_met, |is_met: &bool| *is_met);
    let mark_rows = marks.rows();
    rsx! {
        span { aria_hidden: "true", class: "relative flex size-4 shrink-0",
            for row in mark_rows {
                SwapRow {
                    key: "{row.key}",
                    class: "flex size-4 items-center justify-center",
                    presence: row.presence,
                    motion: variants,
                    {rule_glyph_of(row.item)}
                }
            }
        }
    }
}

/// Rules tick one by one as the password meets them. Rendered inside the
/// password `Field`.
#[component]
pub fn PasswordRules(rules: Vec<PasswordRule>) -> Element {
    let met_count_label = met_count_label_of(&rules);
    rsx! {
        FieldDescription { element: DescriptionElement::Div, class: "pt-2.5",
            ul { class: "grid gap-x-4 gap-y-1.5 sm:grid-cols-2",
                for rule in rules {
                    li { key: "{rule.id}", class: rule_class_of(rule.is_met),
                        RuleMark { is_met: rule.is_met }
                        "{rule.label}"
                    }
                }
            }
            span { aria_live: "polite", class: "sr-only", "{met_count_label}" }
        }
    }
}

/// The reveal button swaps its eye; the value never leaves the field's
/// state. With `auto_focus` the field takes the focus when it opens.
#[component]
pub fn PasswordField(
    label: &'static str,
    value: String,
    auto_complete: &'static str,
    error: Option<String>,
    input_node: Signal<Option<Rc<MountedData>>>,
    #[props(default)] auto_focus: bool,
    read_only: bool,
    on_value_change: EventHandler<String>,
    children: Element,
) -> Element {
    let mut is_revealed = use_signal(|| false);
    let mut input_node = input_node;
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = swap_variants_of(should_reduce_motion());
    let revealed = is_revealed();
    let has_error = error.is_some();
    let input_type = input_type_of(revealed);
    let reveal_label = reveal_label_of(revealed);
    let glyphs = use_swap(&revealed, |is_revealed: &bool| *is_revealed);
    let glyph_rows = glyphs.rows();
    let change_value = move |text: String| on_value_change.call(text);
    let mount_input = move |event: MountedEvent| {
        let node = event.data();
        input_node.set(Some(node.clone()));
        if auto_focus {
            focus_node(node);
        }
    };
    let toggle_reveal = move |_| is_revealed.toggle();
    rsx! {
        Field { invalid: has_error, class: "gap-0",
            FieldLabel { class: "mb-1.5", "{label}" }
            div { class: "relative",
                Input {
                    r#type: input_type,
                    value,
                    autocomplete: auto_complete,
                    autocapitalize: "none",
                    "autocorrect": "off",
                    "spellcheck": "false",
                    readonly: read_only,
                    on_value_change: change_value,
                    onmounted: mount_input,
                    class: "pr-10",
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: reveal_label,
                    aria_pressed: "{revealed}",
                    onclick: toggle_reveal,
                    class: "text-muted-foreground absolute top-1/2 right-0.5 -translate-y-1/2",
                    for row in glyph_rows {
                        SwapRow {
                            key: "{row.key}",
                            class: "flex",
                            presence: row.presence,
                            motion: variants,
                            {reveal_glyph_of(row.item)}
                        }
                    }
                }
            }
            ErrorPresence { error }
            {children}
        }
    }
}
