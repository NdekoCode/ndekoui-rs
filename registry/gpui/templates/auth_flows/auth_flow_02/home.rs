use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{KeyIcon, LogOutIcon, PlusIcon, Trash2Icon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;

use super::data::{Step, passkey_line_of};
use super::parts::StepTitle;
use super::session::Session;

fn row_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_3()
        .py_2p5()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.starting(|look| look.translate_y(px(0.0))))
        .starting(|look| look.translate_y(rems(0.375)).opacity(0.0))
}

pub struct HomeStep {
    key: Key,
    session: Session,
}

roots!(HomeStep);

#[allow(dead_code)]
impl HomeStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for HomeStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        let name = session.name.cloned();
        let passkeys = session.passkeys.cloned();
        let count = passkeys.len();
        let problem = session.prompt_error.cloned();
        Roots::new()
            .child(
                div().look(Look::new().mx_auto()).child(
                    Avatar::new()
                        .look(Look::new().size(rems(3.5)))
                        .seed(name.clone()),
                ),
            )
            .child(
                StepTitle::new()
                    .look(Look::new().items_center().text_center())
                    .title(name)
                    .takes_focus(true)
                    .child(div().child(passkey_line_of(count))),
            )
            .when_some(problem, |parent, problem| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().destructive.opacity(0.1))
                                .text_color(theme().destructive_ink)
                                .rounded(theme().radius_lg)
                                .px_3()
                                .py_2()
                                .text_size(px(13.0)),
                        )
                        .role(Role::Alert)
                        .child(problem),
                )
            })
            .map(|parent| {
                if passkeys.is_empty() {
                    return parent.child(
                        EmptyState::new()
                            .title("No passkeys yet")
                            .description("Add one to sign in without typing."),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().children_look(|look| {
                            look.not_last(|look| {
                                look.border_b(theme().hairline).border_color(theme().border)
                            })
                        }))
                        .role(Role::List)
                        .aria_label("Passkeys")
                        .children(passkeys.into_iter().map(|passkey| {
                            div()
                                .id(passkey.id)
                                .look(row_look())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .keycap_3d()
                                                .text_color(theme().muted_foreground)
                                                .flex()
                                                .size_8()
                                                .flex_shrink_0()
                                                .items_center()
                                                .justify_center()
                                                .rounded(theme().radius_lg),
                                        )
                                        .data("aria-hidden", true)
                                        .child(KeyIcon::new().look(Look::new().size_4())),
                                )
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().flex_1())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .truncate()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(passkey.device.clone()),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(passkey.added.clone()),
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Icon)
                                        .aria_label(format!("Remove {}", passkey.device))
                                        .on_click({
                                            let session = session.clone();
                                            move |_| session.remove_passkey(passkey.id)
                                        })
                                        .child(Trash2Icon::new()),
                                )
                        })),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .size(ButtonSize::Lg)
                            .on_click({
                                let session = session.clone();
                                move |_| session.open_prompt()
                            })
                            .child(PlusIcon::new())
                            .child("Add a passkey"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Lg)
                            .on_click(move |_| session.go_to(Step::Start))
                            .child(LogOutIcon::new())
                            .child("Sign out"),
                    ),
            )
    }
}
