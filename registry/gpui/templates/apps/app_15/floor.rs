use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CoffeeIcon, LeafIcon, LockIcon, PhoneIcon, VolumeXIcon};
use ndekoui_gpui::prelude::*;

use super::data::ROOMS;
use super::face::Face;
use super::model::{ME, Office, Room, RoomId, people_text_of};

fn room_look() -> Look {
    Look::new()
        .bg(theme().card)
        .flex()
        .cursor_pointer()
        .flex_col()
        .items_start()
        .gap_2()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .p_3()
        .text_left()
        .transition(Moves::COLORS | Moves::SHADOW, 200, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .at_container_named("floor", px(768.0), |look| {
            look.absolute().using(|look, vars| {
                look.top(vars.px("y"))
                    .left(vars.px("x"))
                    .h(vars.px("h"))
                    .w(vars.px("w"))
            })
        })
}

fn person_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::Default)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.scale(0.75).opacity(0.0))
}

fn room_look_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new()
            .ring(px(2.0), theme().primary)
            .shadow_css(&[
                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
            ]);
    }
    Look::new()
        .ring(theme().hairline, theme().border)
        .hover(|look| look.bg(theme().foreground.opacity(0.02)))
}

struct RoomGlyph {
    key: Key,
    id: RoomId,
}

component!(RoomGlyph);

impl RoomGlyph {
    #[track_caller]
    pub fn new(id: RoomId) -> Self {
        Self {
            key: Key::here(),
            id,
        }
    }
}

impl RenderOnce for RoomGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, .. } = self;

        match id {
            RoomId::Library => VolumeXIcon::new().into_any_element(),
            RoomId::Focus => LockIcon::new().into_any_element(),
            RoomId::Kitchen => CoffeeIcon::new().into_any_element(),
            RoomId::Garden => LeafIcon::new().into_any_element(),
            _ => Empty.into_any_element(),
        }
    }
}

struct RoomTile {
    key: Key,
    room: Room,
    office: Signal<Office>,
}

component!(RoomTile);

impl RoomTile {
    #[track_caller]
    pub fn new(room: Room, office: Signal<Office>) -> Self {
        Self {
            key: Key::here(),
            room,
            office,
        }
    }
}

impl RenderOnce for RoomTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { room, office, .. } = self;

        let office = office;
        let people = office.read().people_in(room.id);
        let count = office.read().head_count(room.id);
        let is_mine = office.read().my_room == room.id;
        let is_selected = office.read().selected == Some(room.id);
        let status = office.read().status;
        let has_call = is_mine && office.read().call.is_some();
        html::button()
            .look(cn([
                room.style(),
                cn([room_look(), room_look_of(is_selected)]),
            ]))
            .data(format!("room={}", room.name), true)
            .aria_pressed(is_selected)
            .on_click({
                let room = room.clone();
                move |_| office.write().select(room.id)
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .w_full()
                            .items_center()
                            .gap_1p5()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(div().look(Look::new().truncate()).child(room.name))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .svg_look(|look| look.size_3p5()),
                            )
                            .data("aria-hidden", true)
                            .child(RoomGlyph::new(room.id)),
                    )
                    .when(has_call, |parent| {
                        parent.child(
                            PhoneIcon::new().look(
                                Look::new()
                                    .text_color(theme().primary_ink)
                                    .ml_auto()
                                    .size_3p5(),
                            ),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_neg_2()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(people_text_of(count)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .gap_1p5()
                            .at_container_named("floor", px(768.0), |look| look.my_auto())
                            .below_container_named("floor", px(768.0), |look| look.min_h(px(42.0))),
                    )
                    .when(is_mine, |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new().ring(px(2.0), theme().primary).rounded_full(),
                                    person_look(),
                                ]))
                                .child(Face::new(status).look(Look::new().size_9()).name(ME)),
                        )
                    })
                    .children(people.into_iter().map(|person| {
                        html::tag()
                            .key(person.id.to_string())
                            .look(person_look())
                            .title(person.name)
                            .child(
                                Face::new(person.status)
                                    .look(Look::new().size_9())
                                    .name(person.name),
                            )
                    })),
            )
    }
}

pub struct Floor {
    key: Key,
    office: Signal<Office>,
}

component!(Floor);

#[allow(dead_code)]
impl Floor {
    #[track_caller]
    pub fn new(office: Signal<Office>) -> Self {
        Self {
            key: Key::here(),
            office,
        }
    }
}

impl RenderOnce for Floor {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { office, .. } = self;

        div()
            .look(
                Look::new()
                    .container_named("floor")
                    .min_h_0()
                    .flex_1()
                    .overflow_y_scroll()
                    .p_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .grid()
                            .gap_2()
                            .at_container_named("floor", px(512.0), |look| look.grid_cols(2))
                            .at_container_named("floor", px(768.0), |look| {
                                look.block().h_full().min_h(rems(30.0))
                            }),
                    )
                    .role(Role::Group)
                    .aria_label("Floor plan")
                    .children(
                        ROOMS
                            .into_iter()
                            .map(|room| RoomTile::new(room, office).key(room.name)),
                    ),
            )
    }
}
