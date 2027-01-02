use gpui::{Bounds, ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    Icon, PackageIcon, PlusIcon, SearchIcon, SettingsIcon, ShoppingBagIcon, UsersIcon,
};
use ndekoui_gpui::layer::{Anchor, anchor_probe};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::page_moves::focus_on;

#[derive(Clone)]
struct Stop {
    title: &'static str,
    text: &'static str,
    place: fn() -> Look,
}

const STOPS: [Stop; 4] = [
    Stop {
        title: "Everything has a place",
        text: "Orders, stock and customers live in this menu. It stays here on every page.",
        place: || Look::new().sm(|look| look.top_16().left(rems(11.0))),
    },
    Stop {
        title: "Find anything",
        text: "Type a name, an order number or a town. Results come from every page at once.",
        place: || Look::new().sm(|look| look.top_16().left(rems(11.0))),
    },
    Stop {
        title: "Start an order",
        text: "Two minutes are enough: pick the customer, add the loaves, choose the day.",
        place: || Look::new().sm(|look| look.top(rems(7.0)).right_4()),
    },
    Stop {
        title: "Follow the day",
        text: "Each line moves on by itself when the oven, the shelf or the van reports back.",
        place: || Look::new().sm(|look| look.bottom_4().left_4()),
    },
];

const MENU: [(&str, Icon); 4] = [
    ("Orders", ShoppingBagIcon),
    ("Stock", PackageIcon),
    ("Customers", UsersIcon),
    ("Settings", SettingsIcon),
];

const LINES: [(&str, &str); 4] = [
    ("Harbor Row Hotel", "In the oven"),
    ("Pinecrest School", "Packed"),
    ("Saltmarsh Market", "On the road"),
    ("Lock House", "Waiting"),
];

fn frame_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .h(rems(34.0))
        .w_full()
        .min_w_0()
        .max_w(rems(48.0))
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .sm(|look| look.h(rems(28.0)))
}

const LIT_RING: Pixels = px(2.0);

fn veil_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .z(10)
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn veil_color() -> Hsla {
    let theme = theme();
    if theme.is_dark {
        return theme.background.opacity(0.75);
    }
    theme.foreground.opacity(0.35)
}

/// The shade over the desk, open over the lit part and its ring.
fn veil(place: Anchor, lit_place: Anchor) -> impl IntoElement {
    let color = veil_color();
    let ink = paint::hex(color);
    let opacity = color.a;
    let desk_radius = f32::from(theme().radius_xl);
    let opening_radius = f32::from(theme().radius_lg + LIT_RING);
    paint::picture(move |size, _| {
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let opening = lit_place.peek().dilate(LIT_RING);
        let corner = opening.origin - place.peek().origin;
        let left = f32::from(corner.x);
        let top = f32::from(corner.y);
        let opening_width = f32::from(opening.size.width);
        let opening_height = f32::from(opening.size.height);
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
<mask id="shade" maskUnits="userSpaceOnUse" x="0" y="0" width="{width}" height="{height}">
<rect width="{width}" height="{height}" fill="#fff"/>
<rect x="{left}" y="{top}" width="{opening_width}" height="{opening_height}" rx="{opening_radius}" fill="#000"/>
</mask>
<rect width="{width}" height="{height}" rx="{desk_radius}" fill="{ink}" fill-opacity="{opacity}" mask="url(#shade)"/>
</svg>"##
        )
    })
    .absolute()
    .inset_0()
}

fn part_look() -> Look {
    Look::new()
        .rounded(theme().radius_lg)
        .transition(Moves::SHADOW, 200, Curve::Default)
        .when_data("lit", |look| {
            look.bg(theme().card)
                .ring(LIT_RING, theme().primary)
                .relative()
        })
}

fn card_look() -> Look {
    Look::new()
        .surface_raised()
        .absolute()
        .left_3()
        .right_3()
        .bottom_3()
        .z(30)
        .flex()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_4()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .sm(|look| look.left_auto().right_auto().w_72())
        .starting(|look| look.translate_y(rems(0.5)).opacity(0.0))
}

fn free_bottom_look() -> Look {
    Look::new().sm(|look| look.bottom_auto())
}

fn step_dot_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.15))
        .block()
        .size_1p5()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
        .when_data("lit", |look| look.bg(theme().primary))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Tour {
    stop: Option<usize>,
    was_finished: bool,
}

impl Tour {
    fn go_on(&mut self) {
        let Some(stop) = self.stop else {
            return;
        };
        let next = stop + 1;
        self.was_finished = next == STOPS.len();
        self.stop = Some(next).filter(|next| *next < STOPS.len());
    }

    fn go_back(&mut self) {
        self.stop = self.stop.map(|stop| stop.saturating_sub(1));
    }

    fn start(&mut self) {
        self.stop = Some(0);
        self.was_finished = false;
    }

    fn leave(&mut self) {
        self.stop = None;
    }

    fn message(&self) -> &'static str {
        if self.was_finished {
            return "You have seen it all";
        }
        "A tour of four stops, about a minute"
    }
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn next_text_of(stop: usize) -> &'static str {
    if stop + 1 == STOPS.len() {
        return "Finish";
    }
    "Next"
}

fn bottom_look_of(stop: usize) -> Look {
    if stop + 1 == STOPS.len() {
        return Look::new();
    }
    free_bottom_look()
}

fn count_text_of(stop: usize) -> String {
    format!("{} of {}", stop + 1, STOPS.len())
}

pub struct Tour01 {
    key: Key,
}

component!(Tour01);
ndekoui_gpui::default_new!(Tour01);

#[allow(dead_code)]
impl Tour01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tour01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let first = Tour {
            stop: Some(0),
            was_finished: false,
        };
        let tour = use_signal(window, cx, || first);
        let lit_place = use_signal(window, cx, Bounds::default);
        let veil_place = use_signal(window, cx, Bounds::default);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let card_id = {
            let base = base.clone();
            move || {
                let base = base.peek();
                format!("{}-card", *base)
            }
        };
        let start_id = move || {
            let base = base.peek();
            format!("{}-start", *base)
        };
        let settle_focus = {
            let card_id = card_id.clone();
            let start_id = start_id.clone();
            let tour = tour.clone();
            move || {
                if tour.peek().stop.is_some() {
                    focus_on(&card_id());
                    return;
                }
                focus_on(&start_id());
            }
        };
        let go_on = {
            let settle_focus = settle_focus.clone();
            let tour = tour.clone();
            move |_: ClickEvent| {
                tour.write().go_on();
                settle_focus();
            }
        };
        let go_back = {
            let settle_focus = settle_focus.clone();
            let tour = tour.clone();
            move |_: ClickEvent| {
                tour.write().go_back();
                settle_focus();
            }
        };
        let leave = {
            let settle_focus = settle_focus.clone();
            let tour = tour.clone();
            move |_: ClickEvent| {
                tour.write().leave();
                settle_focus();
            }
        };
        let start = {
            let settle_focus = settle_focus.clone();
            let tour = tour.clone();
            move |_: ClickEvent| {
                tour.write().start();
                settle_focus();
            }
        };
        let press_key = {
            let tour = tour.clone();
            move |event: KeyDownEvent| {
                if tour.peek().stop.is_none() {
                    return;
                }
                match html::key_of(&event).to_string().as_str() {
                    "ArrowRight" => tour.write().go_on(),
                    "ArrowLeft" => tour.write().go_back(),
                    "Escape" => tour.write().leave(),
                    _ => return,
                }
                prevent_default();
                settle_focus();
            }
        };
        html::tag()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(48.0))
                    .flex_col()
                    .gap_3(),
            )
            .on_key_down(press_key)
            .child(
                div()
                    .look(frame_look())
                    .role(Role::Group)
                    .aria_label("Bakery desk")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .h_full()
                                    .grid_cols(1)
                                    .grid_lines(&[Track::Auto, Track::Fr(1.0)])
                                    .sm(|look| {
                                        look.grid_rows(1)
                                            .grid_columns(&[Track::Rem(10.0), Track::Fr(1.0)])
                                    }),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .border_color(theme().border)
                                            .min_w_0()
                                            .p_2()
                                            .pb_0()
                                            .sm(|look| look.hairline_r().pb_2()),
                                    )
                                    .role(Role::Complementary)
                                    .child(
                                        html::tag()
                                            .look(cn([
                                                part_look(),
                                                Look::new()
                                                    .flex()
                                                    .flex_wrap()
                                                    .gap_0p5()
                                                    .p_1()
                                                    .sm(|look| look.flex_col().flex_nowrap()),
                                            ]))
                                            .role(Role::List)
                                            .data(
                                                "lit",
                                                present_if(tour.read().stop == Some(0)).is_some(),
                                            )
                                            .data(
                                                "lit=true",
                                                present_if(tour.read().stop == Some(0)).is_some(),
                                            )
                                            .when(tour.read().stop == Some(0), |part| {
                                                part.child(anchor_probe(lit_place))
                                            })
                                            .children((0..MENU.len()).map(|index| {
                                                div()
                                                    .id(index)
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .flex()
                                                            .h_8()
                                                            .flex_shrink_0()
                                                            .items_center()
                                                            .gap_2()
                                                            .rounded(theme().radius_md)
                                                            .px_1p5()
                                                            .text_size(px(13.0))
                                                            .sm(|look| look.px_2())
                                                            .svg_look(|look| look.size_4()),
                                                    )
                                                    .child(
                                                        (MENU[index].1).draw().into_any_element(),
                                                    )
                                                    .child(MENU[index].0)
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_4().p_3())
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_center().gap_2())
                                            .child(
                                                html::tag()
                                                    .look(cn([
                                                        part_look(),
                                                        Look::new().min_w_0().flex_1().p_1(),
                                                    ]))
                                                    .data(
                                                        "lit",
                                                        present_if(tour.read().stop == Some(1))
                                                            .is_some(),
                                                    )
                                                    .data(
                                                        "lit=true",
                                                        present_if(tour.read().stop == Some(1))
                                                            .is_some(),
                                                    )
                                                    .when(tour.read().stop == Some(1), |part| {
                                                        part.child(anchor_probe(lit_place))
                                                    })
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .bg(theme()
                                                                        .foreground
                                                                        .opacity(0.04))
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .flex()
                                                                    .h_8()
                                                                    .items_center()
                                                                    .gap_2()
                                                                    .rounded(theme().radius_md)
                                                                    .px_2p5()
                                                                    .text_size(px(13.0)),
                                                            )
                                                            .child(
                                                                SearchIcon::new()
                                                                    .look(Look::new().size_4()),
                                                            )
                                                            .child("Search"),
                                                    ),
                                            )
                                            .child(
                                                Avatar::new()
                                                    .look(Look::new().size_7())
                                                    .seed("Ines Varga"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .px_1(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_base()
                                                            .line_height(rems(1.5))
                                                            .font_weight(FontWeight::SEMIBOLD),
                                                    )
                                                    .child("Today"),
                                            )
                                            .child(
                                                html::tag()
                                                    .look(cn([part_look(), Look::new().p_1()]))
                                                    .data(
                                                        "lit",
                                                        present_if(tour.read().stop == Some(2))
                                                            .is_some(),
                                                    )
                                                    .data(
                                                        "lit=true",
                                                        present_if(tour.read().stop == Some(2))
                                                            .is_some(),
                                                    )
                                                    .when(tour.read().stop == Some(2), |part| {
                                                        part.child(anchor_probe(lit_place))
                                                    })
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .bg(theme().primary)
                                                                    .text_color(
                                                                        theme().primary_foreground,
                                                                    )
                                                                    .flex()
                                                                    .h_8()
                                                                    .items_center()
                                                                    .gap_1p5()
                                                                    .rounded(theme().radius_md)
                                                                    .px_3()
                                                                    .text_size(px(13.0))
                                                                    .font_weight(
                                                                        FontWeight::MEDIUM,
                                                                    ),
                                                            )
                                                            .child(
                                                                PlusIcon::new()
                                                                    .look(Look::new().size_4()),
                                                            )
                                                            .child("New order"),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        html::tag()
                                            .look(cn([
                                                part_look(),
                                                Look::new().flex().flex_col().p_1(),
                                            ]))
                                            .role(Role::List)
                                            .data(
                                                "lit",
                                                present_if(tour.read().stop == Some(3)).is_some(),
                                            )
                                            .data(
                                                "lit=true",
                                                present_if(tour.read().stop == Some(3)).is_some(),
                                            )
                                            .when(tour.read().stop == Some(3), |part| {
                                                part.child(anchor_probe(lit_place))
                                            })
                                            .children((0..LINES.len()).map(|index| {
                                                div()
                                                    .id(index)
                                                    .look(
                                                        Look::new()
                                                            .hairline_b()
                                                            .border_color(theme().border)
                                                            .flex()
                                                            .h_10()
                                                            .items_center()
                                                            .justify_between()
                                                            .gap_2()
                                                            .px_2()
                                                            .text_size(px(13.0))
                                                            .last(|look| look.border_b_0()),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().truncate())
                                                            .child(LINES[index].0),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .flex_shrink_0()
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(LINES[index].1),
                                                    )
                                            })),
                                    ),
                            ),
                    )
                    .when(tour.read().stop.is_some(), |parent| {
                        parent.child(
                            div()
                                .look(veil_look())
                                .data("aria-hidden", true)
                                .child(anchor_probe(veil_place))
                                .child(veil(veil_place, lit_place)),
                        )
                    })
                    .children(tour.read().stop.into_iter().map(|stop| {
                        html::tag()
                            .key(stop)
                            .look(cn([
                                card_look(),
                                bottom_look_of(stop),
                                (STOPS[stop].place)(),
                            ]))
                            .id(card_id())
                            .tabindex(-1)
                            .role(Role::Dialog)
                            .aria_label(STOPS[stop].title)
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child(STOPS[stop].title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(STOPS[stop].text),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1())
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_center().gap_1())
                                            .role(Role::Image)
                                            .aria_label(count_text_of(stop))
                                            .children((0..STOPS.len()).map(|place| {
                                                html::tag()
                                                    .key(place)
                                                    .look(step_dot_look())
                                                    .data(
                                                        "lit",
                                                        present_if(place == stop).is_some(),
                                                    )
                                                    .data(
                                                        "lit=true",
                                                        present_if(place == stop).is_some(),
                                                    )
                                            })),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().ml_auto())
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .on_click(leave)
                                            .child("Skip"),
                                    )
                                    .when(stop > 0, |parent| {
                                        parent.child(
                                            Button::new()
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::Sm)
                                                .on_click(go_back)
                                                .child("Back"),
                                        )
                                    })
                                    .child(
                                        Button::new()
                                            .size(ButtonSize::Sm)
                                            .on_click(go_on)
                                            .child(next_text_of(stop)),
                                    ),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_9()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .role(Role::Status)
                            .child(tour.read().message()),
                    )
                    .child(
                        Button::new()
                            .id(start_id())
                            .variant(ButtonVariant::Outline)
                            .disabled(tour.read().stop.is_some())
                            .on_click(start)
                            .child("Take the tour"),
                    ),
            )
    }
}
