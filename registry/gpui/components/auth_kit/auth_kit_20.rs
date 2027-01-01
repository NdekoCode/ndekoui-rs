use gpui::ClickEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{BoxIcon, ClockIcon, HistoryIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::auth_kit::parts::account_chip::AccountChip;
use crate::components::auth_kit::parts::password_field::PasswordField;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthHead, SubmitButton};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::Field;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::label::Label;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::ui::textarea::Textarea;

const WORK_MS: u64 = 1000;

const FIRST_DRAFT: &str = "The clinic moves to Mountain Road in March. Patients keep their file number, and the night line stays open during the move.";

fn stage_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .min_h(rems(34.0))
        .w_full()
        .min_w_0()
        .max_w(rems(56.0))
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Session {
    Expired,
    Working,
    Restored,
}

fn password_problem_of(password: &str) -> Option<String> {
    if password.is_empty() {
        return Some("Enter your password".to_string());
    }
    None
}

fn message_of(session: Session) -> &'static str {
    match session {
        Session::Expired => "Your session expired. Sign in to continue.",
        Session::Working => "Signing in",
        Session::Restored => "Signed in again. Your draft is still here.",
    }
}

pub struct AuthKit20 {
    key: Key,
}

component!(AuthKit20);
ndekoui_gpui::default_new!(AuthKit20);

#[allow(dead_code)]
impl AuthKit20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit20 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let draft_id = use_id(window, cx);
        let session = use_signal(window, cx, || Session::Expired);
        let draft = use_signal(window, cx, || FIRST_DRAFT.to_string());
        let password = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let round = use_signal(window, cx, || 0_u32);
        let current = session();
        let is_working = current == Session::Working;
        let is_restored = current == Session::Restored;
        let is_locked = !is_restored;
        let finish = {
            let session = session.clone();
            move || session.set(Session::Restored)
        };
        use_after(
            window,
            cx,
            {
                let session = session.clone();
                move || session() == Session::Working
            },
            WORK_MS,
            finish,
        );

        let change_password = {
            let error = error.clone();
            let password = password.clone();
            move |text: String| {
                password.set(text);
                error.set(None);
            }
        };
        let submit = {
            let error = error.clone();
            let password = password.clone();
            let session = session.clone();
            move |_: FormEvent| {
                prevent_default();
                let problem = password_problem_of(&password.peek());
                let is_ready = problem.is_none();
                error.set(problem);
                if is_ready {
                    session.set(Session::Working);
                }
            }
        };
        let expire = {
            let password = password.clone();
            let round = round.clone();
            move |_: ClickEvent| {
                password.set(String::new());
                *round.write() += 1;
                session.set(Session::Expired);
            }
        };

        div()
            .look(stage_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .border_color(theme().border)
                            .flex()
                            .h(rems(3.5))
                            .flex_shrink_0()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .border_b_1()
                            .px_4(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(BoxIcon::new().look(Look::new().size_4()))
                            .child("Halden"),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .disabled(is_locked)
                            .on_click(expire)
                            .child(ClockIcon::new())
                            .child("Expire again"),
                    ),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(36.0))
                            .flex_1()
                            .flex_col()
                            .gap_4()
                            .p_4()
                            .sm(|look| look.py_8()),
                    )
                    .inert(is_locked)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_lg()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Note to patients"),
                    )
                    .child(
                        Field::new()
                            .look(Look::new().gap_0())
                            .child(
                                Label::new()
                                    .look(Look::new().mb_1p5())
                                    .r#for(draft_id.clone())
                                    .child("Draft"),
                            )
                            .child(
                                Textarea::new()
                                    .look(Look::new().min_h_40())
                                    .id(draft_id)
                                    .value(draft())
                                    .on_value_change(move |text: String| draft.set(text)),
                            ),
                    )
                    .when(
                        is_restored,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .text_size(px(13.0))
                                                .transition(Moves::OPACITY, 200, Curve::Default)
                                                .starting(|look| look.opacity(0.0)),
                                        )
                                        .child(
                                            HistoryIcon::new()
                                                .look(Look::new().size_4().flex_shrink_0()),
                                        )
                                        .child(
                                            "Everything you typed before the session ended is still here.",
                                        ),
                                )
                        },
                    ),
            )
            .child(
                InlineSheet::new()
                    .side(InlineSheetSide::Center)
                    .is_open(is_locked)
                    .on_close(move |_| {})
                    .label("Your session expired")
                    .close_label("Sign in to continue")
                    .closer(InlineSheetCloser::None)
                    .panel_look(Look::new().max_w_96())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_5().p_6())
                            .child(
                                AuthHead::new()
                                    .mark(
                                        StatusOrb::new()
                                            .tone(StatusOrbTone::Warning)
                                            .glyph(ClockIcon::new().into_any_element())
                                            .into_any_element(),
                                    )
                                    .title("Your session expired")
                                    .child(
                                        "You were away for a while. Sign in and carry on where you stopped.",
                                    ),
                            )
                            .child(
                                AccountChip::new()
                                    .name("Dr. Lena Okafor")
                                    .email("lena.okafor@halden.example"),
                            )
                            .child(
                                control::form(
                                    submit,
                                    div()
                                        .look(Look::new().flex().flex_col().gap_4())
                                        .children(
                                            [round()]
                                                .into_iter()
                                                .map(|number| {
                                                    PasswordField::new()
                                                        .key(number.to_string())
                                                        .label("Password")
                                                        .value(password())
                                                        .when_some(error(), |parent, error| parent.error(error))
                                                        .autocomplete("current-password")
                                                        .read_only(is_working)
                                                        .auto_focus(number > 0)
                                                        .on_value_change(change_password)
                                                }),
                                        )
                                        .child(
                                            SubmitButton::new()
                                                .label("Sign back in")
                                                .working_label("Signing in")
                                                .is_working(is_working),
                                        ),
                                ),
                            )
                            .child(
                                PreviewNote::new()
                                    .text("This preview accepts any password."),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message_of(current)))
    }
}
