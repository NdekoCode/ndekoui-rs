use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;

use super::face::Face;
use super::model::{Office, Person, room_of};

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .py_1p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

struct PersonRow {
    key: Key,
    person: Person,
    office: Signal<Office>,
}

component!(PersonRow);

impl PersonRow {
    #[track_caller]
    pub fn new(person: Person, office: Signal<Office>) -> Self {
        Self {
            key: Key::here(),
            person,
            office,
        }
    }
}

impl RenderOnce for PersonRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { person, office, .. } = self;

        let office = office;
        div().child(
            html::button()
                .look(row_look())
                .on_click({
                    let person = person.clone();
                    move |_| office.write().select(person.room)
                })
                .child(Face::new(person.status).name(person.name))
                .child(
                    div()
                        .look(Look::new().min_w_0().flex_1())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .block()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(person.name),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .block()
                                        .truncate()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(format!("{}, {}", room_of(person.room).name, person.doing)),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().sr_only())
                        .child(person.status.label()),
                ),
        )
    }
}

pub struct People {
    key: Key,
    office: Signal<Office>,
}

component!(People);

#[allow(dead_code)]
impl People {
    #[track_caller]
    pub fn new(office: Signal<Office>) -> Self {
        Self {
            key: Key::here(),
            office,
        }
    }
}

impl RenderOnce for People {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { office, .. } = self;

        let office = office;
        let people = office.read().found_people();
        let query = office.read().query.clone();
        div()
            .look(Look::new().flex().min_h_0().flex_1().flex_col().gap_2())
            .child(
                html::tag()
                    .look(Look::new().relative().px_1())
                    .on_key_down(move |_: KeyDownEvent| stop_propagation())
                    .child(
                        SearchIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .pointer_events_none()
                                .absolute()
                                .top_1_2()
                                .left_3p5()
                                .size_4()
                                .translate_y(relative(-0.5)),
                        ),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().pl_8())
                            .r#type("search")
                            .aria_label("Find someone")
                            .placeholder("Find someone")
                            .value(query)
                            .on_value_change({
                                let office = office.clone();
                                move |text: String| office.write().query = text
                            }),
                    ),
            )
            .when(people.is_empty(), |parent| {
                parent.child(
                    EmptyState::new()
                        .title("Nobody by that name")
                        .description("Try a first name or a team."),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_px()
                            .overflow_y_scroll()
                            .px_1()
                            .pb_2(),
                    )
                    .role(Role::List)
                    .children(
                        people.into_iter().map(|person| {
                            PersonRow::new(person, office).key(person.id.to_string())
                        }),
                    ),
            )
    }
}
