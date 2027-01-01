use gpui::Role;
use ndekoui_gpui::icons::HeartIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::carousel::{
    Carousel, CarouselArrows, CarouselContent, CarouselCount, CarouselDots, CarouselItem,
};
use crate::components::ui::mesh_tile::MeshTile;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .min_w_0()
        .max_w_96()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .p_1p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn caption_look() -> Look {
    Look::new()
        .bg(theme().card.opacity(0.9))
        .absolute()
        .left_2()
        .bottom_2()
        .max_w_calc(1.0, px(-16.0))
        .truncate()
        .rounded(theme().radius_md)
        .px_2()
        .py_1()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
}

const ROOMS: [(&str, &str); 5] = [
    ("Living room, facing the lake", "attic living"),
    ("Kitchen with the old stove", "attic kitchen"),
    ("Bedroom under the roof", "attic bedroom"),
    ("Bathroom, round mirror", "attic bath"),
    ("Terrace, evening sun", "attic terrace"),
];

const NIGHTLY: u32 = 95;

fn save_label_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "Remove from saved stays";
    }
    "Save this stay"
}

fn heart_look_of(is_saved: bool) -> Look {
    if is_saved {
        return Look::new()
            .using(|look, vars| look.fill(vars.current()))
            .text_color(theme().destructive_ink)
            .scale(1.1)
            .transition(Moves::MOVE, 150, Curve::Default);
    }
    Look::new().transition(Moves::MOVE, 150, Curve::Default)
}

fn nights_text_of(nights: u32) -> String {
    let total = nights * NIGHTLY;
    match nights {
        1 => format!("1 night, ${total}"),
        _ => format!("{nights} nights, ${total}"),
    }
}

pub struct Carousel01 {
    key: Key,
}

component!(Carousel01);
ndekoui_gpui::default_new!(Carousel01);

#[allow(dead_code)]
impl Carousel01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Carousel01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_saved = use_signal(window, cx, || false);
        let nights = use_signal(window, cx, || 2_u32);
        div()
            .look(card_look())
            .role(Role::Article)
            .aria_label("Copper Attic")
            .child(
                Carousel::new()
                    .look(Look::new().rounded(theme().radius_lg))
                    .aria_label("Photos of Copper Attic")
                    .child(CarouselContent::new().children(ROOMS.into_iter().map(
                        |(caption, seed)| {
                            CarouselItem::new()
                                .key(seed)
                                .look(Look::new().relative())
                                .child(
                                    MeshTile::new()
                                        .look(
                                            Look::new()
                                                .aspect_ratio(4.0 / 3.0)
                                                .h_auto()
                                                .w_full()
                                                .rounded(theme().radius_lg),
                                        )
                                        .seed(seed),
                                )
                                .child(div().look(caption_look()).child(caption))
                        },
                    )))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_10()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .px_1p5()
                                    .pt_1p5(),
                            )
                            .child(CarouselDots::new())
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        CarouselCount::new().look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        ),
                                    )
                                    .child(CarouselArrows::new()),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3().p_2p5())
                    .child(
                        div()
                            .look(Look::new().flex().items_start().justify_between().gap_3())
                            .child(
                                div()
                                    .look(Look::new().min_w_0())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Copper Attic"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Vellin Lake, sleeps 3"),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Icon)
                                    .aria_pressed(is_saved())
                                    .aria_label(save_label_of(is_saved()))
                                    .on_click({
                                        let is_saved = is_saved.clone();
                                        move |_| is_saved.toggle()
                                    })
                                    .child(HeartIcon::new().look(heart_look_of(is_saved()))),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular(),
                                    )
                                    .child(nights_text_of(nights())),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().gap_1())
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Outline)
                                            .disabled(nights() == 1)
                                            .on_click({
                                                let nights = nights.clone();
                                                move |_| *nights.write() -= 1
                                            })
                                            .child("One night less"),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Outline)
                                            .disabled(nights() == 14)
                                            .on_click(move |_| *nights.write() += 1)
                                            .child("One more"),
                                    ),
                            ),
                    ),
            )
    }
}
