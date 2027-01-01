use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{
    ChevronRightIcon, FileTextIcon, Icon, KeyIcon, MessageSquareTextIcon, SmartphoneIcon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, html, toast};

use crate::components::auth_kit::parts::code_check::{CodeCheckField, use_code_check};
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::resend_action::ResendAction;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::auth_card::{
    AuthCard, AuthHead, AuthMark, ErrorPresence, StepSwap, SubmitButton,
};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::spinner::Spinner;

const PREVIEW_CODE: &str = "246810";

const PREVIEW_BACKUP: &str = "4k7m-x2pd";

const KEY_MS: u64 = 2600;

fn choice_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn choice_tile_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .text_color(theme().muted_foreground)
        .flex()
        .size_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .svg_look(|look| look.size_4())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    App,
    Text,
    SecurityKey,
    Backup,
}

const WAYS: [Way; 4] = [Way::App, Way::Text, Way::SecurityKey, Way::Backup];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Challenge(Way),
    Choosing,
    Done,
}

impl Way {
    fn icon(self) -> Icon {
        match self {
            Way::App => SmartphoneIcon,
            Way::Text => MessageSquareTextIcon,
            Way::SecurityKey => KeyIcon,
            Way::Backup => FileTextIcon,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Way::App => "Authenticator app",
            Way::Text => "Text message",
            Way::SecurityKey => "Security key",
            Way::Backup => "Backup code",
        }
    }

    fn detail(self) -> &'static str {
        match self {
            Way::App => "The code your app shows now",
            Way::Text => "To the phone ending in 48",
            Way::SecurityKey => "Plug it in and touch it",
            Way::Backup => "One of the ten you saved",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Way::App => "Enter the code from your app",
            Way::Text => "Enter the code we texted",
            Way::SecurityKey => "Touch your security key",
            Way::Backup => "Enter a backup code",
        }
    }

    fn lead(self) -> &'static str {
        match self {
            Way::App => "Open your authenticator app and look for Halden.",
            Way::Text => "It went to the phone number ending in 48.",
            Way::SecurityKey => "Plug it in, then touch it when it blinks.",
            Way::Backup => "It works once, then cross it off your list.",
        }
    }
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Challenge(Way::App) => "app",
        Step::Challenge(Way::Text) => "text",
        Step::Challenge(Way::SecurityKey) => "security-key",
        Step::Challenge(Way::Backup) => "backup",
        Step::Choosing => "choosing",
        Step::Done => "done",
    }
}

fn plain_code_of(text: &str) -> String {
    let kept = text.chars().filter(char::is_ascii_alphanumeric);
    kept.collect::<String>().to_ascii_lowercase()
}

fn backup_problem_of(text: &str) -> Option<String> {
    let typed = plain_code_of(text);
    if typed.is_empty() {
        return Some("Enter one of your backup codes".to_string());
    }
    let expected = plain_code_of(PREVIEW_BACKUP);
    if typed != expected {
        return Some("That backup code is unknown or already used".to_string());
    }
    None
}

struct ChoiceRow {
    key: Key,
    way: Way,
    on_pick: EventHandler<Way>,
}

component!(ChoiceRow);

impl ChoiceRow {
    #[track_caller]
    pub fn new(way: Way) -> Self {
        Self {
            key: Key::here(),
            way,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(Way) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for ChoiceRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { way, on_pick, .. } = self;

        let glyph = way.icon().draw().into_any_element();
        div().child(
            html::button()
                .look(cn([choice_look(), focus_ring()]))
                .on_click({
                    let way = way.clone();
                    move |_| on_pick.call(way)
                })
                .child(
                    div()
                        .look(choice_tile_look())
                        .data("aria-hidden", true)
                        .child(glyph),
                )
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(way.name()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(way.detail()),
                        ),
                )
                .child(
                    ChevronRightIcon::new().look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .size_4()
                            .flex_shrink_0(),
                    ),
                ),
        )
    }
}

struct WayHead {
    key: Key,
    way: Way,
}

component!(WayHead);

impl WayHead {
    #[track_caller]
    pub fn new(way: Way) -> Self {
        Self {
            key: Key::here(),
            way,
        }
    }
}

impl RenderOnce for WayHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { way, .. } = self;

        let glyph = way.icon().draw().into_any_element();
        AuthHead::new()
            .mark(AuthMark::new().child(glyph).into_any_element())
            .title(way.title())
            .child(way.lead())
    }
}

pub struct AuthKit15 {
    key: Key,
}

component!(AuthKit15);
ndekoui_gpui::default_new!(AuthKit15);

#[allow(dead_code)]
impl AuthKit15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Challenge(Way::App));
        let has_moved = use_signal(window, cx, || false);
        let backup = use_signal(window, cx, String::new);
        let backup_error = use_signal(window, cx, || None::<String>);
        let check = use_code_check(window, cx, PREVIEW_CODE, {
            let step = step.clone();
            move || step.set(Step::Done)
        });
        use_after(
            window,
            cx,
            {
                let step = step.clone();
                move || step() == Step::Challenge(Way::SecurityKey)
            },
            KEY_MS,
            {
                let step = step.clone();
                move || step.set(Step::Done)
            },
        );

        let pick = {
            let backup = backup.clone();
            let backup_error = backup_error.clone();
            let check = check.clone();
            let has_moved = has_moved.clone();
            let step = step.clone();
            move |way: Way| {
                check.reset();
                backup.set(String::new());
                backup_error.set(None);
                has_moved.set(true);
                step.set(Step::Challenge(way));
            }
        };
        let choose = {
            let step = step.clone();
            move |_: ()| step.set(Step::Choosing)
        };
        let start_over = {
            let check = check.clone();
            let step = step.clone();
            move |_: ()| {
                check.reset();
                step.set(Step::Challenge(Way::App));
            }
        };
        let submit_code = {
            let check = check.clone();
            move |_: FormEvent| {
                prevent_default();
                check.submit();
            }
        };
        let change_backup = {
            let backup = backup.clone();
            let backup_error = backup_error.clone();
            move |text: String| {
                backup.set(text);
                backup_error.set(None);
            }
        };
        let submit_backup = {
            let backup = backup.clone();
            let backup_error = backup_error.clone();
            let step = step.clone();
            move |_: FormEvent| {
                prevent_default();
                let problem = backup_problem_of(&backup.peek());
                let is_right = problem.is_none();
                backup_error.set(problem);
                if is_right {
                    step.set(Step::Done);
                }
            }
        };
        let resend = {
            let check = check.clone();
            move |_: ()| {
                check.reset();
                toast::success("Another text would be on its way", ToastOptions::new());
            }
        };

        let current = step();
        let shown_step = Drawing::new({
            let current = current.clone();
            move || match current {
                Step::Challenge(Way::SecurityKey) => Roots::new()
                    .child(WayHead::new(Way::SecurityKey))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .gap_2()
                                    .text_size(px(13.0)),
                            )
                            .role(Role::Status)
                            .child(Spinner::new().label("Waiting"))
                            .child("Waiting for your key"),
                    )
                    .child(
                        StepAction::new()
                            .is_quiet(true)
                            .on_action(choose.clone())
                            .child("Try another way"),
                    )
                    .into_any_element(),
                Step::Challenge(Way::Backup) => Roots::new()
                    .child(WayHead::new(Way::Backup))
                    .child(control::form(
                        submit_backup.clone(),
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                Field::new()
                                    .look(Look::new().gap_0())
                                    .invalid(backup_error.read().is_some())
                                    .child(
                                        FieldLabel::new()
                                            .look(Look::new().mb_1p5())
                                            .child("Backup code"),
                                    )
                                    .child(
                                        Input::new()
                                            .look(Look::new().font_family(MONO))
                                            .value(backup())
                                            .on_value_change(change_backup.clone())
                                            .placeholder("xxxx-xxxx"),
                                    )
                                    .child(ErrorPresence::new().error(backup_error())),
                            )
                            .child(
                                SubmitButton::new()
                                    .label("Use this code")
                                    .working_label("Checking")
                                    .is_working(false),
                            )
                            .child(
                                StepAction::new()
                                    .is_quiet(true)
                                    .on_action(choose.clone())
                                    .child("Try another way"),
                            ),
                    ))
                    .child(
                        PreviewNote::new()
                            .text("The backup code this preview accepts is")
                            .secret(PREVIEW_BACKUP),
                    )
                    .into_any_element(),
                Step::Challenge(way) => Roots::new()
                    .child(WayHead::new(way))
                    .child(control::form(
                        submit_code.clone(),
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                CodeCheckField::new(check)
                                    .label("Six digit code")
                                    .auto_focus(*has_moved.peek()),
                            )
                            .child(
                                SubmitButton::new()
                                    .label("Continue")
                                    .working_label("Checking")
                                    .is_working(check.is_checking()),
                            )
                            .when(way == Way::Text, |parent| {
                                parent.child(
                                    ResendAction::new()
                                        .label("Text me again")
                                        .on_resend(resend.clone()),
                                )
                            })
                            .child(
                                StepAction::new()
                                    .is_quiet(true)
                                    .on_action(choose.clone())
                                    .child("Try another way"),
                            ),
                    ))
                    .child(
                        PreviewNote::new()
                            .text("The code this preview accepts is")
                            .secret(PREVIEW_CODE),
                    )
                    .into_any_element(),
                Step::Choosing => Roots::new()
                    .child(
                        AuthHead::new()
                            .title("Choose another way")
                            .child("Any one of these finishes the sign in."),
                    )
                    .child(
                        div()
                            .look(Look::new().mx_neg_3().flex().flex_col().gap_0p5())
                            .role(Role::List)
                            .children(WAYS.into_iter().map(|way| {
                                ChoiceRow::new(way)
                                    .key(format!("{way:?}"))
                                    .on_pick(pick.clone())
                            })),
                    )
                    .into_any_element(),
                Step::Done => DoneStep::new()
                    .title("You are in")
                    .action("Run the check again")
                    .on_action(start_over.clone())
                    .child(
                        "Both steps passed. We will not ask again on this device for thirty days.",
                    )
                    .into_any_element(),
            }
        });

        AuthCard::new().child(
            StepSwap::new()
                .step_key(key_of(current))
                .content(move || shown_step.clone()),
        )
    }
}
