use gpui::Role;
use ndekoui_gpui::icons::{ChevronLeftIcon, HistoryIcon, MessageSquareTextIcon, UserRoundPlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

#[derive(Clone)]
struct Collaborator {
    name: &'static str,
    is_online: bool,
}

const COLLABORATORS: [Collaborator; 3] = [
    Collaborator {
        name: "Kelly King",
        is_online: true,
    },
    Collaborator {
        name: "Martha Johnson",
        is_online: false,
    },
    Collaborator {
        name: "Linda Green",
        is_online: false,
    },
];

const HIDDEN_COLLABORATORS: i32 = 3;

fn presence_label_of(is_online: bool) -> &'static str {
    if is_online {
        return "Online";
    }
    "Offline"
}

fn presence_color_of(is_online: bool) -> Look {
    if is_online {
        return Look::new().bg(theme().success);
    }
    Look::new().bg(theme().muted_foreground)
}

pub struct Navbar19 {
    key: Key,
}

component!(Navbar19);
ndekoui_gpui::default_new!(Navbar19);

#[allow(dead_code)]
impl Navbar19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar19 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let aria_label = format!("Show {HIDDEN_COLLABORATORS} more collaborators");
        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .px_4()
                    .md(|look| look.px_6()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_16()
                            .items_center()
                            .justify_between()
                            .gap_4(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Icon)
                                    .aria_label("Go back")
                                    .href("#")
                                    .child(ChevronLeftIcon::new()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Basic UI"),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Icon)
                                    .aria_label("Show history")
                                    .child(HistoryIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Icon)
                                    .aria_label("Open comments")
                                    .child(MessageSquareTextIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Icon)
                                    .aria_label("Invite people")
                                    .child(UserRoundPlusIcon::new()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .ml_2()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .max_sm(|look| look.hidden()),
                                    )
                                    .role(Role::List)
                                    .children(COLLABORATORS.iter().map(|collaborator| {
                                        div()
                                            .id(collaborator.name)
                                            .look(Look::new().relative().flex())
                                            .child(
                                                Avatar::new()
                                                    .seed(collaborator.name)
                                                    .role(Role::Image)
                                                    .aria_label(collaborator.name),
                                            )
                                            .child(
                                                div()
                                                    .look(cn([
                                                        Look::new()
                                                            .ring(px(2.0), theme().background)
                                                            .absolute()
                                                            .right_neg_0p5()
                                                            .bottom_neg_0p5()
                                                            .size_2p5()
                                                            .rounded_full(),
                                                        presence_color_of(collaborator.is_online),
                                                    ]))
                                                    .child(
                                                        div().look(Look::new().sr_only()).child(
                                                            presence_label_of(
                                                                collaborator.is_online,
                                                            ),
                                                        ),
                                                    ),
                                            )
                                    }))
                                    .child(
                                        div().look(Look::new().flex()).child(
                                            Button::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular()
                                                        .hover(|look| {
                                                            look.text_color(theme().foreground)
                                                        }),
                                                )
                                                .variant(ButtonVariant::Secondary)
                                                .size(ButtonSize::Icon)
                                                .aria_label(aria_label)
                                                .child(format!("+{HIDDEN_COLLABORATORS}")),
                                        ),
                                    ),
                            ),
                    ),
            )
    }
}
