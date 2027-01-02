#![allow(dead_code, reason = "a page uses only some of the parts")]

use gpui::{FocusHandle, Role};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{CheckIcon, CircleIcon, EyeIcon, EyeOffIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::parts::focus_node;
use super::rules::rules_of;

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

fn rule_look_of(is_met: bool) -> Look {
    if is_met {
        return Look::new()
            .text_color(theme().foreground)
            .flex()
            .items_center()
            .gap_2()
            .transition(Moves::COLORS, 150, Curve::Default);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_center()
        .gap_2()
        .transition(Moves::COLORS, 150, Curve::Default)
}

#[allow(dead_code)]
pub struct PasswordField {
    key: Key,
    label: &'static str,
    value: Signal<String>,
    error: Signal<Option<String>>,
    autocomplete: &'static str,
    read_only: bool,
    takes_focus: bool,
    aside: Option<AnyElement>,
}

component!(PasswordField);

#[allow(dead_code)]
impl PasswordField {
    #[track_caller]
    pub fn new(value: Signal<String>, error: Signal<Option<String>>) -> Self {
        Self {
            key: Key::here(),
            label: "Password",
            value,
            error,
            autocomplete: "current-password",
            read_only: false,
            takes_focus: false,
            aside: None,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn autocomplete(mut self, autocomplete: &'static str) -> Self {
        self.autocomplete = autocomplete;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn takes_focus(mut self, takes_focus: bool) -> Self {
        self.takes_focus = takes_focus;
        self
    }

    pub fn aside(mut self, aside: impl IntoElement) -> Self {
        self.aside = Some(aside.into_any_element());
        self
    }
}

impl RenderOnce for PasswordField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            error,
            read_only,
            takes_focus,
            aside,
            ..
        } = self;

        let is_revealed = use_signal(window, cx, || false);
        let revealed = is_revealed();
        let has_error = error.read().is_some();
        let change = {
            let error = error.clone();
            let value = value.clone();
            move |next: String| {
                value.set(next);
                error.set(None);
            }
        };
        let mount_input = move |event: FocusHandle| {
            if takes_focus {
                focus_node(event);
            }
        };
        Field::new()
            .look(Look::new().gap_0())
            .invalid(has_error)
            .child(
                div()
                    .look(
                        Look::new()
                            .mb_1p5()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(FieldLabel::new().child(label))
                    .children(aside),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().pr_10())
                            .r#type(input_type_of(revealed))
                            .readonly(read_only)
                            .value(value())
                            .on_value_change(change)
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
                            .aria_label(reveal_label_of(revealed))
                            .on_click(move |_| is_revealed.toggle())
                            .child(Swap::new().swap_key(revealed.to_string()).content(move || {
                                if revealed {
                                    EyeOffIcon::new().into_any_element()
                                } else {
                                    EyeIcon::new().into_any_element()
                                }
                            })),
                    ),
            )
            .child(ErrorPresence::new().error(error()))
    }
}

pub struct RuleList {
    key: Key,
    password: Signal<String>,
}

roots!(RuleList);

#[allow(dead_code)]
impl RuleList {
    #[track_caller]
    pub fn new(password: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            password,
        }
    }
}

impl RenderRoots for RuleList {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { password, .. } = self;

        let rules = rules_of(&password.read());
        let met_count = rules.iter().filter(|rule| rule.is_met).count();
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .gap_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .role(Role::List)
                    .children(rules.into_iter().map(|rule| {
                        div()
                            .id(rule.label)
                            .look(rule_look_of(rule.is_met))
                            .child(
                                Swap::new()
                                    .look(Look::new().size_4())
                                    .swap_key(rule.is_met.to_string())
                                    .content({
                                        let rule = rule.clone();
                                        move || {
                                            if rule.is_met {
                                                CheckIcon::new()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().success_foreground)
                                                            .size_3p5(),
                                                    )
                                                    .into_any_element()
                                            } else {
                                                CircleIcon::new()
                                                    .look(Look::new().size_3p5().opacity(0.6))
                                                    .into_any_element()
                                            }
                                        }
                                    }),
                            )
                            .child(rule.label)
                    })),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(format!("{met_count} of {} rules met", rules.len())),
            )
    }
}
