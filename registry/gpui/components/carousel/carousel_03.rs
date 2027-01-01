use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::carousel::{Carousel, CarouselArrows, CarouselContent, CarouselItem};

fn card_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .w_full()
        .min_w_0()
        .max_w(rems(42.0))
        .rounded(theme().radius_2xl)
        .p_4()
}

fn day_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .items_start()
        .gap_2()
        .rounded(theme().radius_xl)
        .p_3()
        .text_left()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(2.0), theme().ring))
        .active(|look| look.scale(0.98))
}

fn day_on_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.08))
        .ring_color(theme().primary.opacity(0.5))
}

const PEEK: f64 = 2.4;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Outing {
    day: &'static str,
    title: &'static str,
    detail: &'static str,
    places: u32,
}

const OUTINGS: [Outing; 7] = [
    Outing {
        day: "Mon 4",
        title: "Dawn bird walk",
        detail: "Meet at the weir at 5:40. Two hours, flat ground, bring binoculars if you have some.",
        places: 6,
    },
    Outing {
        day: "Tue 5",
        title: "Bread from the wood oven",
        detail: "Shape a loaf at 14:00, take it home warm at 17:00.",
        places: 2,
    },
    Outing {
        day: "Wed 6",
        title: "Rowing for beginners",
        detail: "Life jackets are there. You will get wet up to the knees.",
        places: 0,
    },
    Outing {
        day: "Thu 7",
        title: "Map reading",
        detail: "Three hours in the hills with a paper map and no phone.",
        places: 9,
    },
    Outing {
        day: "Fri 8",
        title: "Moth evening",
        detail: "A lamp, a white sheet and a biologist. Starts at 21:30.",
        places: 14,
    },
    Outing {
        day: "Sat 9",
        title: "Long ridge hike",
        detail: "Eighteen kilometres, 700 metres up. Good shoes only.",
        places: 1,
    },
    Outing {
        day: "Sun 10",
        title: "Quiet morning swim",
        detail: "The lake is at 17 degrees. Soup afterwards.",
        places: 5,
    },
];

fn places_text_of(places: u32) -> String {
    match places {
        0 => "Full".to_string(),
        1 => "1 place left".to_string(),
        _ => format!("{places} places left"),
    }
}

fn places_tone_of(places: u32) -> BadgeVariant {
    match places {
        0 => BadgeVariant::Secondary,
        1 | 2 => BadgeVariant::Warning,
        _ => BadgeVariant::Success,
    }
}

fn tone_of(is_picked: bool) -> Look {
    if is_picked {
        return day_on_look();
    }
    Look::new()
}

pub struct Carousel03 {
    key: Key,
}

component!(Carousel03);
ndekoui_gpui::default_new!(Carousel03);

#[allow(dead_code)]
impl Carousel03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Carousel03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let picked = use_signal(window, cx, || 0_usize);
        let outing = OUTINGS[picked()];
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Outings of the week")
            .child(
                Carousel::new()
                    .look(Look::new().rounded(theme().radius_xl))
                    .aria_label("Days")
                    .slides_per_view(PEEK)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .pb_3(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("This week at the lodge"),
                            )
                            .child(CarouselArrows::new()),
                    )
                    .child(
                        CarouselContent::new().children(OUTINGS.into_iter().enumerate().map(
                            |(index, outing)| {
                                CarouselItem::new()
                                    .key(outing.day)
                                    .look(Look::new().p_1())
                                    .child(
                                        html::button()
                                            .look(cn([day_look(), tone_of(picked() == index)]))
                                            .aria_pressed(picked() == index)
                                            .on_click({
                                                let picked = picked.clone();
                                                move |_| picked.set(index)
                                            })
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .tabular(),
                                                    )
                                                    .child(outing.day),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .line_clamp(2)
                                                            .min_h_10()
                                                            .text_size(px(13.0))
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(outing.title),
                                            )
                                            .child(
                                                Badge::new()
                                                    .variant(places_tone_of(outing.places))
                                                    .child(places_text_of(outing.places)),
                                            ),
                                    )
                            },
                        )),
                    ),
            )
            .child(
                div()
                    .look(Look::new().px_1().pt_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(format!("{}, {}", outing.day, outing.title)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_h_10()
                                    .text_size(px(13.0)),
                            )
                            .child(outing.detail),
                    ),
            )
    }
}
