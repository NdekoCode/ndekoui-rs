use gpui::{FocusHandle, Role};
use ndekoui_gpui::character_limit::js_length;
use ndekoui_gpui::control;
use ndekoui_gpui::icons::{CheckIcon, CircleIcon, EyeIcon, EyeOffIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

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

fn rule_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_2()
        .transition(Moves::COLORS, 150, Curve::Default)
}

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

fn rule_ink_of(is_met: bool) -> Look {
    if is_met {
        return Look::new().text_color(theme().foreground);
    }
    Look::new()
}

fn rule_look_of(is_met: bool) -> Look {
    let ink = rule_ink_of(is_met);
    cn([rule_look(), ink])
}

fn rule_glyph_of(is_met: bool) -> AnyElement {
    if is_met {
        return div()
            .look(
                Look::new()
                    .bg(theme().success.opacity(0.15))
                    .text_color(theme().success_foreground)
                    .flex()
                    .size_4()
                    .items_center()
                    .justify_center()
                    .rounded_full(),
            )
            .child(
                CheckIcon::new()
                    .look(Look::new().size_2p5())
                    .stroke_width(2.5),
            )
            .into_any_element();
    }
    CircleIcon::new()
        .look(
            Look::new()
                .text_color(theme().muted_foreground.opacity(0.6))
                .size_3p5(),
        )
        .into_any_element()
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

fn reveal_glyph_of(is_revealed: bool) -> AnyElement {
    if is_revealed {
        return EyeOffIcon::new().into_any_element();
    }
    EyeIcon::new().into_any_element()
}

fn focus_node(node: FocusHandle) {
    spawn(async move {
        control::focus(&node);
    });
}

struct SwapRow {
    key: Key,
    look: Look,
    presence: PresenceRow,
    motion: PresenceMotion,
    children: Vec<AnyElement>,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            presence,
            motion,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for SwapRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            look,
            presence,
            motion,
            children,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([look, presence.look()]))
            .children(children)
            .carried(presence)
    }
}

struct RuleMark {
    key: Key,
    is_met: bool,
}

component!(RuleMark);

impl RuleMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_met: false,
        }
    }

    pub fn is_met(mut self, is_met: bool) -> Self {
        self.is_met = is_met;
        self
    }
}

impl RenderOnce for RuleMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_met, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = swap_variants_of(should_reduce_motion());
        let marks = use_swap(window, cx, &is_met, |is_met: &bool| *is_met);
        let mark_rows = marks.rows();
        div()
            .look(Look::new().relative().flex().size_4().flex_shrink_0())
            .data("aria-hidden", true)
            .children(mark_rows.into_iter().map(|row| {
                SwapRow::new(row.presence, variants)
                    .key(row.key.to_string())
                    .look(Look::new().flex().size_4().items_center().justify_center())
                    .child(rule_glyph_of(row.item))
            }))
    }
}

pub struct PasswordRules {
    key: Key,
    rules: Vec<PasswordRule>,
}

component!(PasswordRules);

#[allow(dead_code)]
impl PasswordRules {
    #[track_caller]
    pub fn new(rules: Vec<PasswordRule>) -> Self {
        Self {
            key: Key::here(),
            rules,
        }
    }
}

impl RenderOnce for PasswordRules {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { rules, .. } = self;

        let met_count_label = met_count_label_of(&rules);
        FieldDescription::new()
            .look(Look::new().pt_2p5())
            .element(DescriptionElement::Div)
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .gap_x_4()
                            .gap_y_1p5()
                            .sm(|look| look.grid_cols(2)),
                    )
                    .role(Role::List)
                    .children(rules.into_iter().map(|rule| {
                        div()
                            .id(rule.id)
                            .look(rule_look_of(rule.is_met))
                            .child(RuleMark::new().is_met(rule.is_met))
                            .child(rule.label.clone())
                    })),
            )
            .child(div().look(Look::new().sr_only()).child(met_count_label))
    }
}

#[allow(dead_code)]
pub struct PasswordField {
    key: Key,
    label: &'static str,
    value: String,
    auto_complete: &'static str,
    error: Option<String>,
    input_node: Signal<Option<FocusHandle>>,
    auto_focus: bool,
    read_only: bool,
    on_value_change: EventHandler<String>,
    children: Vec<AnyElement>,
}

component!(PasswordField);

#[allow(dead_code)]
impl PasswordField {
    #[track_caller]
    pub fn new(input_node: Signal<Option<FocusHandle>>) -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: String::new(),
            auto_complete: "",
            error: None,
            input_node,
            auto_focus: false,
            read_only: false,
            on_value_change: Callback::new(|_| {}),
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn auto_complete(mut self, auto_complete: &'static str) -> Self {
        self.auto_complete = auto_complete;
        self
    }

    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.auto_focus = auto_focus;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl ParentElement for PasswordField {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PasswordField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            error,
            input_node,
            auto_focus,
            read_only,
            on_value_change,
            children,
            ..
        } = self;

        let is_revealed = use_signal(window, cx, || false);
        let input_node = input_node;
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = swap_variants_of(should_reduce_motion());
        let revealed = is_revealed();
        let has_error = error.is_some();
        let input_type = input_type_of(revealed);
        let reveal_label = reveal_label_of(revealed);
        let glyphs = use_swap(window, cx, &revealed, |is_revealed: &bool| *is_revealed);
        let glyph_rows = glyphs.rows();
        let change_value = move |text: String| on_value_change.call(text);
        let mount_input = move |event: FocusHandle| {
            let node = event;
            input_node.set(Some(node.clone()));
            if auto_focus {
                focus_node(node);
            }
        };
        let toggle_reveal = move |_| is_revealed.toggle();
        Field::new()
            .look(Look::new().gap_0())
            .invalid(has_error)
            .child(FieldLabel::new().look(Look::new().mb_1p5()).child(label))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().pr_10())
                            .r#type(input_type)
                            .value(value)
                            .readonly(read_only)
                            .on_value_change(change_value)
                            .on_mounted(mount_input),
                    )
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .absolute()
                                    .top_1_2()
                                    .right_0p5()
                                    .translate_y(relative(-0.5)),
                            )
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(reveal_label)
                            .aria_pressed(revealed)
                            .on_click(toggle_reveal)
                            .children(glyph_rows.into_iter().map(|row| {
                                SwapRow::new(row.presence, variants)
                                    .key(row.key.to_string())
                                    .look(Look::new().flex())
                                    .child(reveal_glyph_of(row.item))
                            })),
                    ),
            )
            .child(ErrorPresence::new().when_some(error, |parent, error| parent.error(error)))
            .children(children)
    }
}
