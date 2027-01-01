use gpui::{ClickEvent, Empty, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{CheckIcon, LoaderCircleIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::auth_kit::parts::account_picture::{PicturePicker, PictureShape};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::auth_card::{AuthCard, AuthHead, ErrorPresence, StepSwap, SubmitButton};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const CHECK_MS: u64 = 500;

const SAVE_MS: u64 = 1100;

const MIN_USERNAME: usize = 3;

const MAX_USERNAME: usize = 20;

const TAKEN: [&str; 3] = ["ines", "admin", "halden"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum NameCheck {
    Empty,
    Short,
    Checking,
    Free,
    Taken,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Editing,
    Saving,
    Saved,
}

fn check_of(username: &str, checked: &str) -> NameCheck {
    if username.is_empty() {
        return NameCheck::Empty;
    }
    if username.len() < MIN_USERNAME {
        return NameCheck::Short;
    }
    if username != checked {
        return NameCheck::Checking;
    }
    if TAKEN.contains(&username) {
        return NameCheck::Taken;
    }
    NameCheck::Free
}

fn line_of(check: NameCheck, username: &str) -> String {
    match check {
        NameCheck::Empty => "People mention you with it. You can change it later.".to_string(),
        NameCheck::Short => format!("At least {MIN_USERNAME} characters"),
        NameCheck::Checking => "Checking".to_string(),
        NameCheck::Free => format!("@{username} is yours"),
        NameCheck::Taken => format!("@{username} belongs to someone else"),
    }
}

fn tone_of(check: NameCheck) -> Look {
    match check {
        NameCheck::Free => Look::new()
            .text_color(theme().success_foreground)
            .text_xs()
            .line_height(rems(1.0)),
        NameCheck::Taken => Look::new()
            .text_color(theme().destructive_ink)
            .text_xs()
            .line_height(rems(1.0)),
        _ => Look::new()
            .text_color(theme().muted_foreground)
            .text_xs()
            .line_height(rems(1.0)),
    }
}

fn key_of(check: NameCheck) -> &'static str {
    match check {
        NameCheck::Checking => "checking",
        NameCheck::Free => "free",
        NameCheck::Taken => "taken",
        _ => "none",
    }
}

fn username_of(text: &str) -> String {
    let lower = text.to_lowercase();
    let is_allowed = |character: &char| character.is_ascii_alphanumeric() || *character == '_';
    let allowed = lower.chars().filter(is_allowed);
    allowed.take(MAX_USERNAME).collect()
}

fn name_problem_of(name: &str) -> Option<String> {
    if name.trim().is_empty() {
        return Some("Tell people what to call you".to_string());
    }
    None
}

fn seed_of(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "New person".to_string();
    }
    trimmed.to_string()
}

fn step_key_of(phase: Phase) -> &'static str {
    if phase == Phase::Saved {
        return "saved";
    }
    "form"
}

fn check_glyph(check: NameCheck) -> AnyElement {
    match check {
        NameCheck::Checking => LoaderCircleIcon::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .size_4()
                    .animate(Animation::Spin),
            )
            .into_any_element(),
        NameCheck::Free => CheckIcon::new()
            .look(Look::new().text_color(theme().success_foreground).size_4())
            .into_any_element(),
        NameCheck::Taken => XIcon::new()
            .look(Look::new().text_color(theme().destructive_ink).size_4())
            .into_any_element(),
        _ => Empty.into_any_element(),
    }
}

pub struct AuthKit45 {
    key: Key,
}

component!(AuthKit45);
ndekoui_gpui::default_new!(AuthKit45);

#[allow(dead_code)]
impl AuthKit45 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit45 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let picture = use_signal(window, cx, || None::<String>);
        let name = use_signal(window, cx, String::new);
        let name_error = use_signal(window, cx, || None::<String>);
        let username = use_signal(window, cx, String::new);
        let checked = use_signal(window, cx, String::new);
        let phase = use_signal(window, cx, || Phase::Editing);
        let timeouts = use_timeouts(window, cx);
        let check = check_of(&username.read(), &checked.read());
        let is_taken = check == NameCheck::Taken;
        let is_free = check == NameCheck::Free;
        let has_error = name_error.read().is_some();
        let seed = seed_of(&name.read());

        use_cleanup_effect(window, cx, {
            let username = username.clone();
            move || {
                let current = username();
                let finish = {
                    let checked = checked.clone();
                    move || checked.set(current)
                };
                let timer = start_timeout(finish, CHECK_MS);
                on_cleanup(move || timer.clear());
            }
        });

        let submit = {
            let is_free = is_free.clone();
            let name = name.clone();
            let name_error = name_error.clone();
            let phase = phase.clone();
            move |_: FormEvent| {
                prevent_default();
                let problem = name_problem_of(&name.peek());
                let has_problem = problem.is_some();
                name_error.set(problem);
                let is_editing = *phase.peek() == Phase::Editing;
                let can_save = !has_problem && is_free && is_editing;
                if can_save {
                    phase.set(Phase::Saving);
                    timeouts.schedule(
                        {
                            let phase = phase.clone();
                            move || phase.set(Phase::Saved)
                        },
                        SAVE_MS,
                    );
                }
            }
        };
        let edit = {
            let phase = phase.clone();
            let picture = picture.clone();
            move |_: ClickEvent| {
                picture.set(None);
                phase.set(Phase::Editing);
            }
        };
        let step = Drawing::new({
            let phase = phase.clone();
            move || match phase() {
                Phase::Saved => Roots::new()
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap_3()
                                    .text_center(),
                            )
                            .role(Role::Status)
                            .map(|parent| {
                                if let Some(url) = picture() {
                                    return parent.child(
                                        img(url)
                                            .look(
                                                Look::new()
                                                    .size_20()
                                                    .rounded_full()
                                                    .object_fit(ObjectFit::Cover),
                                            )
                                            .aria_label(""),
                                    );
                                }
                                parent.child(
                                    Avatar::new().look(Look::new().size_20()).seed(seed.clone()),
                                )
                            })
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_lg()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance(),
                                            )
                                            .child(seed.clone()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(format!("@{username}")),
                                    ),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Lg)
                            .on_click(edit.clone())
                            .child("Edit the profile"),
                    )
                    .into_any_element(),
                _ => Roots::new()
                    .child(
                        AuthHead::new()
                            .title("Complete your profile")
                            .child("This is how colleagues recognise you."),
                    )
                    .child(control::form(
                        submit.clone(),
                        div()
                            .look(Look::new().flex().flex_col().gap_5())
                            .child(
                                PicturePicker::new(PictureShape::Round)
                                    .label("Your picture")
                                    .on_picture({
                                        let picture = picture.clone();
                                        move |url: Option<String>| picture.set(url)
                                    })
                                    .fallback(
                                        Avatar::new()
                                            .look(Look::new().size_full())
                                            .seed(seed.clone())
                                            .into_any_element(),
                                    ),
                            )
                            .child(
                                Field::new()
                                    .look(Look::new().gap_0())
                                    .invalid(has_error)
                                    .child(
                                        FieldLabel::new()
                                            .look(Look::new().mb_1p5())
                                            .child("Display name"),
                                    )
                                    .child(
                                        Input::new()
                                            .placeholder("Ines Valcourt")
                                            .value(name())
                                            .on_value_change({
                                                let name = name.clone();
                                                let name_error = name_error.clone();
                                                move |value: String| {
                                                    name.set(value);
                                                    name_error.set(None);
                                                }
                                            }),
                                    )
                                    .child(ErrorPresence::new().error(name_error())),
                            )
                            .child(
                                Field::new()
                                    .look(Look::new().gap_1p5())
                                    .invalid(is_taken)
                                    .child(FieldLabel::new().child("Username"))
                                    .child(
                                        div()
                                            .look(Look::new().relative())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .pointer_events_none()
                                                            .absolute()
                                                            .top_0()
                                                            .bottom_0()
                                                            .left_2p5()
                                                            .flex()
                                                            .items_center()
                                                            .text_base()
                                                            .line_height(rems(1.5))
                                                            .md(|look| look.text_size(px(13.0))),
                                                    )
                                                    .child("@"),
                                            )
                                            .child(
                                                Input::new()
                                                    .look(
                                                        Look::new()
                                                            .pl_8()
                                                            .pr_9()
                                                            .md(|look| look.pl_7()),
                                                    )
                                                    .placeholder("ines_v")
                                                    .value(username())
                                                    .on_value_change({
                                                        let username = username.clone();
                                                        move |value: String| {
                                                            username.set(username_of(&value))
                                                        }
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .absolute()
                                                            .top_0()
                                                            .bottom_0()
                                                            .right_2p5()
                                                            .flex()
                                                            .items_center(),
                                                    )
                                                    .child(
                                                        Swap::new()
                                                            .swap_key(key_of(check))
                                                            .content({
                                                                let check = check.clone();
                                                                move || check_glyph(check)
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(tone_of(check))
                                            .child(line_of(check, &username.read())),
                                    ),
                            )
                            .child(
                                SubmitButton::new()
                                    .label("Save and continue")
                                    .working_label("Saving")
                                    .is_working(phase() == Phase::Saving)
                                    .disabled(!is_free),
                            ),
                    ))
                    .into_any_element(),
            }
        });
        AuthCard::new().child(
            StepSwap::new()
                .step_key(step_key_of(phase()))
                .content(move || step.clone()),
        )
    }
}
