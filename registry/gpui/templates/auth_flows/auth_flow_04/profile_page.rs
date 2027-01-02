use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, toast};

use crate::components::ui::auth_card::SubmitButton;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::console::Console;
use super::data::{Profile, WORK_MS};
use super::panel::Panel;
use super::parts::{TextField, focus_problem, use_delay};
use super::rules::{email_problem_of, required_problem_of};

pub struct ProfilePage {
    key: Key,
    console: Console,
}

component!(ProfilePage);

#[allow(dead_code)]
impl ProfilePage {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
        }
    }
}

impl RenderOnce for ProfilePage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { console, .. } = self;

        let name = use_signal(window, cx, || console.profile.peek().name.clone());
        let email = use_signal(window, cx, || console.profile.peek().email.clone());
        let title = use_signal(window, cx, || console.profile.peek().title.clone());
        let name_error = use_signal(window, cx, || None::<String>);
        let email_error = use_signal(window, cx, || None::<String>);
        let title_error = use_signal(window, cx, || None::<String>);
        let is_saving = use_signal(window, cx, || false);

        let draft = use_memo(window, cx, {
            let email = email.clone();
            let name = name.clone();
            let title = title.clone();
            move || Profile {
                name: name.read().trim().to_string(),
                email: email.read().trim().to_string(),
                title: title.read().trim().to_string(),
            }
        });
        let is_changed = *draft.read() != *console.profile.read();

        use_delay(window, cx, is_saving, WORK_MS, {
            let console = console.clone();
            let draft = draft.clone();
            let is_saving = is_saving.clone();
            move || {
                is_saving.set(false);
                let profile = draft.peek().clone();
                console.save_profile(profile);
                toast::success("Profile saved", ToastOptions::new());
            }
        });

        let save = {
            let email = email.clone();
            let email_error = email_error.clone();
            let is_changed = is_changed.clone();
            let is_saving = is_saving.clone();
            let name = name.clone();
            let name_error = name_error.clone();
            move |_: FormEvent| {
                prevent_default();
                let is_busy = *is_saving.peek();
                if is_busy || !is_changed {
                    return;
                }
                let name_problem = required_problem_of(&name.peek(), "Enter your name");
                let email_problem = email_problem_of(&email.peek());
                let has_problem = name_problem.is_some() || email_problem.is_some();
                name_error.set(name_problem);
                email_error.set(email_problem);
                if has_problem {
                    focus_problem();
                    return;
                }
                is_saving.set(true);
            }
        };

        let discard = {
            let email = email.clone();
            let email_error = email_error.clone();
            let name = name.clone();
            let name_error = name_error.clone();
            let title = title.clone();
            let title_error = title_error.clone();
            move |_| {
                let saved = console.profile.peek().clone();
                name.set(saved.name);
                email.set(saved.email);
                title.set(saved.title);
                name_error.set(None);
                email_error.set(None);
                title_error.set(None);
            }
        };

        Panel::new().child(control::form(
            save,
            div()
                .look(Look::new().flex().flex_col().gap_5())
                .child(
                    div()
                        .look(Look::new().flex().items_center().gap_4())
                        .child(
                            Avatar::new()
                                .look(Look::new().size(rems(3.5)))
                                .seed(draft.read().name.clone()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0)),
                                )
                                .child("Your picture is drawn from your name."),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().grid().gap_4().sm(|look| look.grid_cols(2)))
                        .child(
                            TextField::new(name, name_error)
                                .label("Name")
                                .autocomplete("name")
                                .read_only(is_saving()),
                        )
                        .child(
                            TextField::new(title, title_error)
                                .label("Job title")
                                .autocomplete("organization-title")
                                .read_only(is_saving()),
                        ),
                )
                .child(
                    TextField::new(email, email_error)
                        .label("Email")
                        .kind("email")
                        .autocomplete("email")
                        .hint("You sign in with this address.")
                        .read_only(is_saving()),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_wrap().justify_end().gap_2())
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Lg)
                                .disabled(!is_changed || is_saving())
                                .focusable_when_disabled(true)
                                .on_click(discard)
                                .child("Discard"),
                        )
                        .child(
                            SubmitButton::new()
                                .look(Look::new().w_auto())
                                .label("Save changes")
                                .working_label("Saving")
                                .is_working(is_saving())
                                .disabled(!is_changed),
                        ),
                ),
        ))
    }
}
