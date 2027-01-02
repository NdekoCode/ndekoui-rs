use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{ArchiveIcon, LogOutIcon, PlusIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;

use super::data::{CHORES, PRODUCT_NAME, Step, first_name_of};
use super::parts::{BrandLine, StepTitle, focus_title};
use super::session::Session;

fn done_text_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .min_w_0()
        .flex_1()
        .truncate()
        .text_size(px(13.0))
        .line_through()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn open_text_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .min_w_0()
        .flex_1()
        .truncate()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
}

#[derive(Clone, PartialEq, Eq)]
struct Chore {
    id: usize,
    label: String,
    owner: String,
    is_done: bool,
}

fn first_chores() -> Vec<Chore> {
    let chores = CHORES.iter().enumerate().map(|(id, (label, owner))| Chore {
        id,
        label: label.to_string(),
        owner: owner.to_string(),
        is_done: false,
    });
    chores.collect()
}

fn text_look_of(is_done: bool) -> Look {
    if is_done {
        return done_text_look();
    }
    open_text_look()
}

fn left_line_of(chores: &[Chore]) -> String {
    let left = chores.iter().filter(|chore| !chore.is_done).count();
    match left {
        0 => "Everything is done.".to_string(),
        1 => "1 thing left for the house.".to_string(),
        _ => format!("{left} things left for the house."),
    }
}

pub struct HomeScreen {
    key: Key,
    session: Session,
}

component!(HomeScreen);

#[allow(dead_code)]
impl HomeScreen {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderOnce for HomeScreen {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { session, .. } = self;

        let chores = use_signal(window, cx, first_chores);
        let next_id = use_signal(window, cx, || CHORES.len());
        let draft = use_signal(window, cx, String::new);

        let first_name = first_name_of(&session.name.read());
        let owner = session.name.cloned();
        let done_count = chores.read().iter().filter(|chore| chore.is_done).count();
        let left_line = left_line_of(&chores.read());
        let is_empty = chores.read().is_empty();
        let is_draft_empty = draft.read().trim().is_empty();

        let add = {
            let chores = chores.clone();
            let draft = draft.clone();
            move |_: FormEvent| {
                prevent_default();
                let label = draft.peek().trim().to_string();
                if label.is_empty() {
                    return;
                }
                let id = *next_id.peek();
                let chore = Chore {
                    id,
                    label,
                    owner: "You".to_string(),
                    is_done: false,
                };
                chores.write().push(chore);
                *next_id.write() += 1;
                draft.set(String::new());
            }
        };

        let clear_done = {
            let chores = chores.clone();
            move |_| {
                chores.write().retain(|chore| !chore.is_done);
                focus_title();
            }
        };

        let toggle = {
            let chores = chores.clone();
            move |id: usize| {
                let mut list = chores.write();
                let found = list.iter_mut().find(|chore| chore.id == id);
                if let Some(chore) = found {
                    chore.is_done = !chore.is_done;
                }
            }
        };

        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .flex()
                    .min_h(vh(100.0))
                    .w_full()
                    .flex_col()
                    .gap_10()
                    .px_4()
                    .py_6()
                    .sm(|look| look.px_8()),
            )
            .data("auth-page", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(42.0))
                            .items_center()
                            .justify_between()
                            .gap_4(),
                    )
                    .child(
                        BrandLine::new()
                            .name(PRODUCT_NAME)
                            .child(ArchiveIcon::new().look(Look::new().size_4())),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(Avatar::new().seed(owner))
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .on_click(move |_| session.go_to(Step::SignIn))
                                    .child(LogOutIcon::new())
                                    .child("Sign out"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(42.0))
                            .flex_col()
                            .gap_6(),
                    )
                    .role(Role::Main)
                    .child(
                        StepTitle::new()
                            .title(format!("Good evening, {first_name}"))
                            .takes_focus(true)
                            .child(left_line),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .rounded(theme().radius_xl)
                                    .p_2(),
                            )
                            .role(Role::Region)
                            .aria_label("House list")
                            .child(control::form(
                                add,
                                div()
                                    .look(Look::new().flex().items_center().gap_2().p_1p5())
                                    .child(
                                        Input::new()
                                            .look(Look::new().min_w_0().flex_1())
                                            .aria_label("Add something to the list")
                                            .placeholder("Add something for the house")
                                            .value(draft())
                                            .on_value_change(move |next: String| draft.set(next)),
                                    )
                                    .child(
                                        Button::new()
                                            .r#type("submit")
                                            .size(ButtonSize::Lg)
                                            .disabled(is_draft_empty)
                                            .child(PlusIcon::new())
                                            .child("Add"),
                                    ),
                            ))
                            .when(is_empty, |parent| {
                                parent.child(
                                    EmptyState::new()
                                        .title("Nothing on the list")
                                        .description("Add the first thing the house needs."),
                                )
                            })
                            .child(div().look(Look::new()).role(Role::List).children(
                                chores().into_iter().map(|chore| {
                                    div().id(chore.id).child(
                                        html::label()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .cursor_pointer()
                                                    .items_center()
                                                    .gap_3()
                                                    .rounded(theme().radius_lg)
                                                    .px_2p5()
                                                    .py_2p5()
                                                    .transition(Moves::COLORS, 150, Curve::Default)
                                                    .hover(|look| {
                                                        look.bg(theme().foreground.opacity(0.03))
                                                    }),
                                            )
                                            .child(
                                                Checkbox::new()
                                                    .checked(chore.is_done)
                                                    .on_checked_change({
                                                        let chore = chore.clone();
                                                        let toggle = toggle.clone();
                                                        move |_| toggle(chore.id)
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .look(text_look_of(chore.is_done))
                                                    .child(chore.label.clone()),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .flex_shrink_0()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(chore.owner.clone()),
                                            ),
                                    )
                                }),
                            )),
                    )
                    .when(done_count > 0, |parent| {
                        parent.child(
                            Button::new()
                                .look(Look::new().w_fit())
                                .variant(ButtonVariant::Outline)
                                .on_click(clear_done)
                                .child("Clear finished"),
                        )
                    }),
            )
    }
}
