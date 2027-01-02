use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{Icon, LeafIcon, MapPinIcon, PackageIcon, SunIcon, TruckIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::page_moves::{named_place, scroll_to_start, use_named_scroll};

use super::parts::reading::{Reading, follow, section_id_of, section_mark};

struct Scene {
    name: &'static str,
    title: &'static str,
    text: &'static str,
    wash: fn() -> Look,
    icon: Icon,
}

const SCENES: [Scene; 5] = [
    Scene {
        name: "Morning",
        title: "Up before the gulls",
        text: "The first oven is lit at four. By six there is bread on every shelf.",
        wash: || Look::new().bg(theme().chart_1.opacity(0.1)),
        icon: SunIcon,
    },
    Scene {
        name: "Bread",
        title: "Six loaves, no more",
        text: "We bake a short list and bake it every day, so each one gets our full attention.",
        wash: || Look::new().bg(theme().chart_2.opacity(0.1)),
        icon: PackageIcon,
    },
    Scene {
        name: "Grain",
        title: "From eleven kilometres away",
        text: "One mill, two farmers, and a field you can see from the shop door on a clear day.",
        wash: || Look::new().bg(theme().chart_3.opacity(0.1)),
        icon: LeafIcon,
    },
    Scene {
        name: "Delivery",
        title: "At your door by eight",
        text: "The van does the coast road first, then the hill. Order before nine in the evening.",
        wash: || Look::new().bg(theme().chart_4.opacity(0.1)),
        icon: TruckIcon,
    },
    Scene {
        name: "Visit",
        title: "Come and taste",
        text: "Harbor Row 14, every day but Monday. The end piece of the rye is free.",
        wash: || Look::new().bg(theme().primary.opacity(0.1)),
        icon: MapPinIcon,
    },
];

fn frame_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().border)
        .relative()
        .h(rems(26.0))
        .w_full()
        .min_w_0()
        .max_w(rems(56.0))
        .overflow_hidden()
        .rounded(theme().radius_xl)
}

fn scroller_look() -> Look {
    Look::new()
        .h_full()
        .overflow_y_scroll()
        .focus_visible(|look| look.inset_ring(px(2.0), theme().ring.opacity(0.4)))
}

fn scene_look() -> Look {
    Look::new()
        .flex()
        .h(rems(26.0))
        .flex_col()
        .justify_end()
        .gap_3()
        .p_6()
        .pr_16()
        .sm(|look| look.p_10().pr_40())
}

fn dot_button_look() -> Look {
    Look::new()
        .group("dot")
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .justify_end()
        .gap_2p5()
        .rounded_full()
        .px_2()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
}

fn dot_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.25))
        .block()
        .size_2()
        .rounded_full()
        .transition(Moves::COLORS | Moves::MOVE, 200, Curve::OutStrong)
        .group_hover("dot", |look| look.bg(theme().foreground.opacity(0.5)))
        .group_data("dot", "aria-current=true", |look| {
            look.bg(theme().primary).scale(1.5)
        })
        .motion_reduce(|look| look.transition_moves(Moves::COLORS))
}

fn dot_name_look() -> Look {
    Look::new()
        .translate_x(rems(0.25))
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .opacity(0.0)
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::Default)
        .group_hover("dot", |look| look.translate_x(px(0.0)).opacity(1.0))
        .group_focus_visible("dot", |look| look.translate_x(px(0.0)).opacity(1.0))
        .group_data("dot", "aria-current=true", |look| {
            look.translate_x(px(0.0)).opacity(1.0)
        })
        .max_sm(|look| look.hidden())
}

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("true")
}

fn neighbour_of(index: usize, key: &str) -> Option<usize> {
    let last = SCENES.len() - 1;
    match key {
        "ArrowUp" => Some(index.saturating_sub(1)),
        "ArrowDown" => Some((index + 1).min(last)),
        "Home" => Some(0),
        "End" => Some(last),
        _ => None,
    }
}

pub struct Scrollspy03 {
    key: Key,
}

component!(Scrollspy03);
ndekoui_gpui::default_new!(Scrollspy03);

#[allow(dead_code)]
impl Scrollspy03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Scrollspy03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reading = use_signal(window, cx, Reading::default);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let pages = use_named_scroll(window, cx, &base.peek());
        let go_to = {
            let base = base.clone();
            move |index: usize| {
                let base = base.peek();
                scroll_to_start(&base, &section_id_of(&base, index), 0.0);
            }
        };
        let press_key = {
            let go_to = go_to.clone();
            let reading = reading.clone();
            move |event: KeyDownEvent| {
                let index = reading.peek().index;
                if let Some(next) = neighbour_of(index, &html::key_of(&event).to_string()) {
                    prevent_default();
                    go_to(next);
                }
            }
        };
        html::tag()
            .look(frame_look())
            .on_key_down(press_key)
            .child(
                html::tag()
                    .scroller(pages)
                    .look(scroller_look())
                    .id(base.peek().clone())
                    .tabindex(0)
                    .role(Role::Region)
                    .aria_label("About the bakery")
                    .on_scroll({
                        let reading = reading.clone();
                        move |_| follow(&base.peek(), reading)
                    })
                    .children((0..SCENES.len()).map(|index| {
                        div()
                            .id(index)
                            .look(cn([scene_look(), (SCENES[index].wash)()]))
                            .role(Role::Region)
                            .aria_label(SCENES[index].name)
                            .child(named_place(section_id_of(&base.peek(), index)))
                            .child(section_mark(&base.peek(), index))
                            .child(
                                html::tag()
                                    .look(
                                        Look::new()
                                            .using(|look, vars| {
                                                look.chip_3d(vars.color_or("chip", vars.current()))
                                            })
                                            .mb_auto()
                                            .flex()
                                            .size_12()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_xl)
                                            .svg_look(|look| look.size_6()),
                                    )
                                    .child((SCENES[index].icon).draw().into_any_element()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_3xl()
                                            .line_height(rems(2.25))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .sm(|look| {
                                                look.text_size(rems(2.25)).line_height(rems(2.5))
                                            }),
                                    )
                                    .child(SCENES[index].title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .max_w(rems(28.0))
                                            .text_sm()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(SCENES[index].text),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .right_2()
                            .flex()
                            .flex_col()
                            .items_stretch()
                            .justify_center()
                            .gap_0p5()
                            .sm(|look| look.right_4()),
                    )
                    .role(Role::Navigation)
                    .aria_label("Sections")
                    .children((0..SCENES.len()).map(|index| {
                        html::button()
                            .key(index)
                            .look(dot_button_look())
                            .aria_label(SCENES[index].name)
                            .when_some(current_of(reading.read().index == index), |parent, text| {
                                parent.aria_current(text)
                            })
                            .on_click({
                                let go_to = go_to.clone();
                                let index = index.clone();
                                move |_| go_to(index)
                            })
                            .child(
                                div()
                                    .look(dot_name_look())
                                    .data("aria-hidden", true)
                                    .child(SCENES[index].name),
                            )
                            .child(div().look(dot_look()).data("aria-hidden", true))
                    })),
            )
    }
}
