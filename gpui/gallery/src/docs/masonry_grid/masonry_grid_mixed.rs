use gpui::Role;
use ndekoui_gpui::icons::{CheckIcon, SunIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::masonry_grid::{MasonryGrid, MasonryGridItem, MasonryGridLayout};
use crate::components::ui::avatar::Avatar;

fn card_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_xl)
        .p_4()
}

fn check_look() -> Look {
    Look::new()
        .size_4()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
}

const PLAN: &str = "Leave the harbour at 08:30, lunch at the ridge hut, and walk down before the light goes. The last ferry is at 20:10.";

#[derive(Clone)]
struct PackedItem {
    label: &'static str,
    is_done: bool,
}

const PACKING: [PackedItem; 4] = [
    PackedItem {
        label: "Two warm layers",
        is_done: true,
    },
    PackedItem {
        label: "Ferry tickets",
        is_done: true,
    },
    PackedItem {
        label: "Long lens",
        is_done: false,
    },
    PackedItem {
        label: "Headlamp",
        is_done: false,
    },
];

fn check_tone(is_done: bool) -> Look {
    if is_done {
        return Look::new()
            .bg(theme().primary)
            .text_color(theme().primary_foreground);
    }
    Look::new().ring(theme().hairline, theme().foreground.opacity(0.2))
}

fn photo_card(src: &str, title: &str) -> AnyElement {
    div()
        .look(cn([card_look(), Look::new().p_2()]))
        .child(
            img(src.to_string())
                .look(
                    Look::new()
                        .aspect_ratio(4.0 / 3.0)
                        .w_full()
                        .rounded(theme().radius_lg)
                        .object_fit(ObjectFit::Cover),
                )
                .aria_label(title.to_string()),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .px_1()
                        .pb_1()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(title.to_string()),
        )
        .into_any_element()
}

fn member_card(name: &str, note: &str) -> AnyElement {
    div()
        .look(cn([
            card_look(),
            Look::new().flex_row().items_center().gap_3(),
        ]))
        .child(Avatar::new().seed(name.to_string()))
        .child(
            div()
                .look(Look::new().flex().flex_col())
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().foreground)
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(name.to_string()),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(note.to_string()),
                ),
        )
        .into_any_element()
}

fn plan_card() -> AnyElement {
    div()
        .look(card_look())
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().foreground)
                        .text_sm()
                        .line_height(rems(1.25))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child("Plan for Saturday"),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_size(px(13.0))
                        .line_height(relative(1.625)),
                )
                .child(PLAN),
        )
        .into_any_element()
}

fn packed_row(item: &PackedItem) -> AnyElement {
    let own_check_look = cn([check_look(), check_tone(item.is_done)]);

    div()
        .id(item.label)
        .look(
            Look::new()
                .text_color(theme().foreground)
                .flex()
                .items_center()
                .gap_2()
                .text_size(px(13.0)),
        )
        .child(div().look(own_check_look).when(item.is_done, |parent| {
            parent.child(CheckIcon::new().look(Look::new().size_3()))
        }))
        .child(item.label)
        .into_any_element()
}

fn packing_card() -> AnyElement {
    div()
        .look(card_look())
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().foreground)
                        .text_sm()
                        .line_height(rems(1.25))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child("Packing"),
        )
        .child(
            div()
                .look(Look::new().flex().flex_col().gap_1p5())
                .role(Role::List)
                .children(PACKING.iter().map(packed_row)),
        )
        .into_any_element()
}

fn weather_card() -> AnyElement {
    div()
        .look(cn([
            card_look(),
            Look::new().flex_row().items_center().gap_3(),
        ]))
        .child(
            div()
                .look(
                    Look::new()
                        .keycap_3d()
                        .size_9()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_lg),
                )
                .child(SunIcon::new().look(Look::new().size_4())),
        )
        .child(
            div()
                .look(Look::new().flex().flex_col())
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().foreground)
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .tabular(),
                        )
                        .child("Saturday, 17 degrees"),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child("Clear sky, light wind from the west"),
                ),
        )
        .into_any_element()
}

fn budget_card() -> AnyElement {
    div()
        .look(card_look())
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child("Shared costs"),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().foreground)
                        .text_2xl()
                        .line_height(rems(2.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .tabular(),
                )
                .child("1,240"),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child("Split between 4 people"),
        )
        .into_any_element()
}

fn items() -> Vec<MasonryGridItem> {
    vec![
        MasonryGridItem::new(
            "ridge",
            photo_card("/images/scenes/scene-03.svg", "Day 3, the north ridge"),
        ),
        MasonryGridItem::new("plan", plan_card()),
        MasonryGridItem::new("ines", member_card("Ines Laurent", "Joined the trip")),
        MasonryGridItem::new("packing", packing_card()),
        MasonryGridItem::new(
            "dunes",
            photo_card("/images/scenes/scene-06.svg", "Day 4, the dunes"),
        ),
        MasonryGridItem::new("weather", weather_card()),
        MasonryGridItem::new("tomas", member_card("Tomas Reyes", "Booked the lake house")),
        MasonryGridItem::new(
            "night",
            photo_card("/images/scenes/scene-07.svg", "Day 5, night camp"),
        ),
        MasonryGridItem::new("budget", budget_card()),
    ]
}

pub struct MasonryGridMixed {
    key: Key,
}

component!(MasonryGridMixed);
ndekoui_gpui::default_new!(MasonryGridMixed);

#[allow(dead_code)]
impl MasonryGridMixed {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MasonryGridMixed {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(48.0)).px_4().py_8())
            .child(
                MasonryGrid::new()
                    .items(items())
                    .layout(MasonryGridLayout::Balanced)
                    .column_width(200.0)
                    .max_columns(3_usize)
                    .gap(12.0),
            )
    }
}
