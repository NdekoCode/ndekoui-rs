use leptos::attr::custom::custom_attribute;
use leptos::ev;
use leptos::html::Input as InputElement;
use leptos::prelude::*;
use ndekoui_leptos::character_limit::js_length;
use ndekoui_leptos::icons::{CheckIcon, CircleIcon, EyeIcon, EyeOffIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

/// Whether the rule named `id` is met.
fn is_met_of(rules: &[PasswordRule], id: &str) -> bool {
    let rule = rules.iter().find(|rule| rule.id == id);
    rule.is_some_and(|rule| rule.is_met)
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

fn rule_glyph_of(is_met: bool) -> AnyView {
    if is_met {
        return view! {
            <span class="bg-success/15 text-success-foreground flex size-4 items-center justify-center rounded-full">
                <CheckIcon stroke_width=2.5 class="size-2.5" />
            </span>
        }
        .into_any();
    }
    view! { <CircleIcon class="text-muted-foreground/60 size-3.5" /> }.into_any()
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

fn reveal_glyph_of(is_revealed: bool) -> AnyView {
    if is_revealed {
        return view! { <EyeOffIcon /> }.into_any();
    }
    view! { <EyeIcon /> }.into_any()
}

/// One value of a swap, entering and leaving its place.
#[component]
fn SwapRow(
    class: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    children: Children,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class=class style=move || presence.style() node_ref=presence.node()>
            {children()}
        </span>
    }
}

/// The rule's mark: a circle, swapped for a check once the rule is met.
#[component]
fn RuleMark(is_met: Signal<bool>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let marks = use_swap(is_met, |is_met: &bool| *is_met);
    view! {
        <span aria-hidden="true" class="relative flex size-4 shrink-0">
            <For each=move || marks.rows() key=|row| row.key let:row>
                <SwapRow
                    class="flex size-4 items-center justify-center"
                    presence=row.presence
                    motion=variants
                >
                    {rule_glyph_of(row.item)}
                </SwapRow>
            </For>
        </span>
    }
}

/// One rule, its mark and its ink following the password.
#[component]
fn RuleRow(id: &'static str, label: String, rules: Signal<Vec<PasswordRule>>) -> impl IntoView {
    let is_met = Signal::derive(move || rules.with(|rules| is_met_of(rules, id)));
    let class = move || rule_class_of(is_met.get());
    view! {
        <li class=class>
            <RuleMark is_met=is_met />
            {label}
        </li>
    }
}

/// Rules tick one by one as the password meets them. Rendered inside the
/// password `Field`.
#[component]
pub fn PasswordRules(#[prop(into)] rules: Signal<Vec<PasswordRule>>) -> impl IntoView {
    let met_count_label = move || rules.with(|rules| met_count_label_of(rules));
    view! {
        <FieldDescription element=DescriptionElement::Div class="pt-2.5">
            <ul class="grid gap-x-4 gap-y-1.5 sm:grid-cols-2">
                <For each=move || rules.get() key=|rule| rule.id let:rule>
                    <RuleRow id=rule.id label=rule.label rules=rules />
                </For>
            </ul>
            <span aria-live="polite" class="sr-only">
                {met_count_label}
            </span>
        </FieldDescription>
    }
}

/// The reveal button swaps its eye; the value never leaves the field's
/// state. With `auto_focus` the field takes the focus when it opens.
#[component]
pub fn PasswordField(
    label: &'static str,
    #[prop(into)] value: Signal<String>,
    auto_complete: &'static str,
    #[prop(into)] error: Signal<Option<String>>,
    input_ref: NodeRef<InputElement>,
    #[prop(optional)] auto_focus: bool,
    #[prop(into)] read_only: Signal<bool>,
    #[prop(into)] on_value_change: Callback<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let is_revealed = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let input_type = move || input_type_of(is_revealed.get());
    let reveal_label = move || reveal_label_of(is_revealed.get());
    let pressed = move || is_revealed.get().to_string();
    let glyphs = use_swap(
        Signal::derive(move || is_revealed.get()),
        |is_revealed: &bool| *is_revealed,
    );
    let toggle_reveal = Callback::new(move |_: ev::MouseEvent| {
        is_revealed.update(|current| *current = !*current);
    });
    Effect::new(move |_| {
        if !auto_focus {
            return;
        }
        let Some(input) = input_ref.get() else {
            return;
        };
        let _ = input.focus();
    });
    view! {
        <Field invalid=has_error class="gap-0">
            <FieldLabel class="mb-1.5">{label}</FieldLabel>
            <div class="relative">
                <Input
                    node_ref=input_ref
                    attr:r#type=input_type
                    attr:autocomplete=auto_complete
                    attr:autocapitalize="none"
                    attr:spellcheck="false"
                    attr:readonly=move || read_only.get()
                    value=value
                    on_value_change=on_value_change
                    class="pr-10"
                    {..custom_attribute("autocorrect", "off")}
                />
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=reveal_label
                    attr:aria-pressed=pressed
                    on_click=toggle_reveal
                    class="text-muted-foreground absolute top-1/2 right-0.5 -translate-y-1/2"
                >
                    <For each=move || glyphs.rows() key=|row| row.key let:row>
                        <SwapRow class="flex" presence=row.presence motion=variants>
                            {reveal_glyph_of(row.item)}
                        </SwapRow>
                    </For>
                </Button>
            </div>
            <ErrorPresence error=error />
            {children.map(|children| children())}
        </Field>
    }
}
