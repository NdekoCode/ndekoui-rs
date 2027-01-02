use gpui::{Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};
use crate::components::ui::input::Input;
use crate::components::ui::switch::Switch;

use super::dom::hold_typing;
use super::model::email_problem;
use super::store::{Store, act};

struct InviteForm {
    key: Key,
    store: Store,
    guests: Vec<String>,
}

component!(InviteForm);

impl InviteForm {
    #[track_caller]
    pub fn new(store: Store, guests: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            store,
            guests,
        }
    }
}

impl RenderOnce for InviteForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { store, guests, .. } = self;

        let email = use_signal(window, cx, String::new);
        let problem = use_signal(window, cx, || None::<&'static str>);
        let submit = {
            let email = email.clone();
            let problem = problem.clone();
            move |_: FormEvent| {
                prevent_default();
                let typed = email.peek().clone();
                let found = email_problem(&typed, &guests);
                problem.set(found);
                if found.is_none() {
                    act(store, |recorder| recorder.invite(&typed));
                    email.set(String::new());
                }
            }
        };
        let change = {
            let email = email.clone();
            let problem = problem.clone();
            move |text: String| {
                email.set(text);
                problem.set(None);
            }
        };
        control::form(
            submit,
            div()
                .look(Look::new().flex().flex_col().gap_1p5())
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .sm(|look| look.flex_row()),
                        )
                        .child(
                            Input::new()
                                .look(Look::new().min_w_0().sm(|look| look.flex_1()))
                                .r#type("email")
                                .aria_label("Email address")
                                .aria_invalid(problem().is_some())
                                .placeholder("name@company.example")
                                .value(email())
                                .on_value_change(change)
                                .on_key_down(move |event: KeyDownEvent| hold_typing(&event)),
                        )
                        .child(Button::new().r#type("submit").child("Give access")),
                )
                .when_some(problem(), |parent, text| {
                    parent.child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().destructive_ink)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .role(Role::Alert)
                            .child(text),
                    )
                }),
        )
    }
}

struct GuestRow {
    key: Key,
    store: Store,
    email: String,
}

component!(GuestRow);

impl GuestRow {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            email: String::new(),
        }
    }

    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = email.into();
        self
    }
}

impl RenderOnce for GuestRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, email, .. } = self;

        let removed = email.clone();
        div()
            .look(
                Look::new()
                    .flex()
                    .h_9()
                    .items_center()
                    .gap_2p5()
                    .transition(Moves::OPACITY, 150, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .child(Avatar::new().look(Look::new().size_6()).seed(email.clone()))
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0)),
                    )
                    .child(email.clone()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Remove the access of {email}"))
                    .on_click(move |_| act(store, |recorder| recorder.uninvite(&removed)))
                    .child(XIcon::new()),
            )
    }
}

pub struct ShareDialog {
    key: Key,
    store: Store,
}

component!(ShareDialog);

#[allow(dead_code)]
impl ShareDialog {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for ShareDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let is_open = store.read().is_sharing;
        let meeting = store.read().meeting().cloned();
        let Some(meeting) = meeting else {
            return Empty.into_any_element();
        };
        let people = count_of(meeting.guests.len(), "person", Some("people"));
        let has_guests = !meeting.guests.is_empty();
        Dialog::new()
            .open(is_open)
            .on_open_change({
                let store = store.clone();
                move |is_open: bool| act(store, |recorder| recorder.is_sharing = is_open)
            })
            .child(
                DialogContent::new()
                    .look(Look::new().sm(|look| look.max_w(rems(28.0))))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_5())
                            .child(
                                DialogHeader::new()
                                    .child(DialogTitle::new().child("Share this meeting"))
                                    .child(
                                        DialogDescription::new()
                                            .child(
                                                "People you add can read the transcript, the summary and the actions.",
                                            ),
                                    ),
                            )
                            .child(InviteForm::new(store, meeting.guests.clone()))
                            .when(
                                has_guests,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(Look::new().flex().flex_col().gap_1())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().muted_foreground)
                                                                .text_xs()
                                                                .line_height(rems(1.0))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child(format!("{people} with access")),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new().flex().max_h_40().flex_col().overflow_y_scroll(),
                                                        )
                                                        .role(Role::List)
                                                        .children(
                                                            meeting
                                                                .guests
                                                                .iter()
                                                                .cloned()
                                                                .map(|email| {
                                                                    GuestRow::new(store).key(email.clone()).email(email)
                                                                }),
                                                        ),
                                                ),
                                        )
                                },
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.04))
                                            .flex()
                                            .flex_col()
                                            .gap_3()
                                            .rounded(theme().radius_xl)
                                            .p_3(),
                                    )
                                    .child(
                                        html::label()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .cursor_pointer()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap_3(),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_size(px(13.0))
                                                                    .font_weight(FontWeight::MEDIUM),
                                                            )
                                                            .child("Anyone with the link"),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child("They can read, but not change anything."),
                                                    ),
                                            )
                                            .child(
                                                Switch::new()
                                                    .checked(meeting.is_link_on)
                                                    .aria_label("Anyone with the link can read")
                                                    .on_checked_change(move |is_on: bool| act(
                                                        store,
                                                        |recorder| recorder.set_link(is_on),
                                                    )),
                                            ),
                                    )
                                    .when(
                                        meeting.is_link_on,
                                        |parent| {
                                            parent
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .flex()
                                                                .items_center()
                                                                .gap_2()
                                                                .transition(Moves::OPACITY, 150, Curve::Default)
                                                                .starting(|look| look.opacity(0.0)),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .bg(theme().background)
                                                                        .text_color(theme().muted_foreground)
                                                                        .min_w_0()
                                                                        .flex_1()
                                                                        .truncate()
                                                                        .rounded(theme().radius_md)
                                                                        .px_2p5()
                                                                        .py_1p5()
                                                                        .text_xs()
                                                                        .line_height(rems(1.0)),
                                                                )
                                                                .child(meeting.link()),
                                                        )
                                                        .child(
                                                            CopyButton::new()
                                                                .text(meeting.link())
                                                                .label("Copy the link"),
                                                        ),
                                                )
                                        },
                                    ),
                            ),
                    ),
            )
            .into_any_element()
    }
}
