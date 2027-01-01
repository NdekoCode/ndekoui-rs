use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{HomeIcon, SlidersIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::drawer::{
    Drawer, DrawerBody, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader,
    DrawerTitle, DrawerTrigger,
};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::slider::Slider;
use crate::components::ui::switch::Switch;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(28.0))
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn bar_look() -> Look {
    Look::new()
        .flex_1()
        .rounded_t(theme().radius_sm)
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn option_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().border)
        .h_8()
        .cursor_pointer()
        .rounded_full()
        .px_3()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn option_on_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
        .ring_color(theme().primary.opacity(0.4))
}

const KINDS: [&str; 3] = ["Studio", "Cabin", "House"];

const TOP_PRICE: u32 = 240;

const LOWEST_PRICE: u32 = 60;

const PRICE_STEP: u32 = 20;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stay {
    name: &'static str,
    kind: &'static str,
    price: u32,
    has_kitchen: bool,
}

const STAYS: [Stay; 8] = [
    Stay {
        name: "Fern Studio",
        kind: "Studio",
        price: 72,
        has_kitchen: true,
    },
    Stay {
        name: "Copper Attic",
        kind: "Studio",
        price: 95,
        has_kitchen: false,
    },
    Stay {
        name: "Pine Ridge Cabin",
        kind: "Cabin",
        price: 118,
        has_kitchen: true,
    },
    Stay {
        name: "Lake Hut",
        kind: "Cabin",
        price: 84,
        has_kitchen: false,
    },
    Stay {
        name: "Orchard House",
        kind: "House",
        price: 210,
        has_kitchen: true,
    },
    Stay {
        name: "The Boat Shed",
        kind: "Cabin",
        price: 146,
        has_kitchen: true,
    },
    Stay {
        name: "Garden Loft",
        kind: "Studio",
        price: 104,
        has_kitchen: true,
    },
    Stay {
        name: "Stone Farm",
        kind: "House",
        price: 178,
        has_kitchen: true,
    },
];

#[derive(Clone, Debug, PartialEq)]
struct Filters {
    kinds: Vec<&'static str>,
    top_price: u32,
    needs_kitchen: bool,
}

impl Filters {
    fn new() -> Self {
        Self {
            kinds: Vec::new(),
            top_price: TOP_PRICE,
            needs_kitchen: false,
        }
    }

    fn toggle_kind(&mut self, kind: &'static str) {
        if self.kinds.contains(&kind) {
            self.kinds.retain(|listed| *listed != kind);
            return;
        }
        self.kinds.push(kind);
    }

    fn accepts(&self, stay: &Stay) -> bool {
        let is_kind = self.kinds.is_empty() || self.kinds.contains(&stay.kind);
        let is_affordable = stay.price <= self.top_price;
        let is_equipped = stay.has_kitchen || !self.needs_kitchen;
        is_kind && is_affordable && is_equipped
    }

    fn count(&self) -> usize {
        let has_price = self.top_price < TOP_PRICE;
        self.kinds.len() + usize::from(has_price) + usize::from(self.needs_kitchen)
    }
}

fn results_of(filters: &Filters) -> Vec<Stay> {
    let kept = STAYS.into_iter().filter(|stay| filters.accepts(stay));
    kept.collect()
}

fn show_label_of(count: usize) -> String {
    if count == 0 {
        return "No stay matches".to_string();
    }
    let stays = count_of(count, "stay", None);
    format!("Show {stays}")
}

fn trigger_label_of(count: usize) -> String {
    if count == 0 {
        return "Filters".to_string();
    }
    format!("Filters, {count}")
}

fn price_from(values: &[f64]) -> u32 {
    values
        .first()
        .map(|value| *value as u32)
        .unwrap_or(TOP_PRICE)
}

fn bars() -> Vec<(u32, usize)> {
    let starts = (LOWEST_PRICE..TOP_PRICE).step_by(PRICE_STEP as usize);
    let counted = starts.map(|start| {
        let end = start + PRICE_STEP;
        let inside = STAYS
            .iter()
            .filter(|stay| (start..end).contains(&stay.price));
        (end, inside.count())
    });
    counted.collect()
}

fn bar_style_of(count: usize) -> Look {
    let height = 12 + count * 40;
    Look::new().h(relative(height as f32 / 100.0))
}

fn bar_tone_of(is_inside: bool) -> Look {
    if is_inside {
        return Look::new().bg(theme().primary.opacity(0.6));
    }
    Look::new().bg(theme().foreground.opacity(0.1))
}

fn option_tone_of(is_on: bool) -> Look {
    if is_on {
        return option_on_look();
    }
    Look::new()
}

pub struct Drawer03 {
    key: Key,
}

component!(Drawer03);
ndekoui_gpui::default_new!(Drawer03);

#[allow(dead_code)]
impl Drawer03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Drawer03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let applied = use_signal(window, cx, Filters::new);
        let draft = use_signal(window, cx, Filters::new);
        let results = results_of(&applied.read());
        let is_empty = results.is_empty();
        let found = results_of(&draft.read()).len();
        let count = applied.read().count();
        let top_price = draft.read().top_price;
        let trigger = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let results_text = count_of(results.len(), "stay", None);
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Stays")
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        div()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Stays near Vellin Lake"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(results_text),
                            ),
                    )
                    .child(
                        Drawer::new()
                            .on_open_change({
                                let applied = applied.clone();
                                let draft = draft.clone();
                                move |next: bool| {
                                    if next {
                                        draft.set(applied.cloned());
                                    }
                                }
                            })
                            .child(
                                DrawerTrigger::new()
                                    .look(trigger)
                                    .child(SlidersIcon::new())
                                    .child(trigger_label_of(count)),
                            )
                            .child(
                                DrawerContent::new()
                                    .look(Look::new().max_w(rems(28.0)))
                                    .child(
                                        DrawerHeader::new()
                                            .child(DrawerTitle::new().child("Filter the stays"))
                                            .child(DrawerDescription::new().child(
                                                "Nothing changes in the list until you press Show.",
                                            )),
                                    )
                                    .child(
                                        DrawerBody::new()
                                            .look(Look::new().flex().flex_col().gap_6())
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_2())
                                                    .role(Role::Group)
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .mb_2()
                                                                    .text_size(px(13.0))
                                                                    .font_weight(
                                                                        FontWeight::MEDIUM,
                                                                    ),
                                                            )
                                                            .child("Kind of place"),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .flex()
                                                                    .flex_wrap()
                                                                    .gap_2(),
                                                            )
                                                            .children(KINDS.into_iter().map(
                                                                |kind| {
                                                                    html::button()
                                                                        .key(kind)
                                                                        .look(cn([
                                                                            option_look(),
                                                                            option_tone_of(
                                                                                draft
                                                                                    .read()
                                                                                    .kinds
                                                                                    .contains(
                                                                                        &kind,
                                                                                    ),
                                                                            ),
                                                                        ]))
                                                                        .aria_pressed(
                                                                            draft
                                                                                .read()
                                                                                .kinds
                                                                                .contains(&kind),
                                                                        )
                                                                        .on_click({
                                                                            let draft =
                                                                                draft.clone();
                                                                            let kind = kind;
                                                                            move |_| {
                                                                                draft
                                                                                    .write()
                                                                                    .toggle_kind(
                                                                                        kind,
                                                                                    )
                                                                            }
                                                                        })
                                                                        .child(kind)
                                                                },
                                                            )),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .mb_2()
                                                                    .flex()
                                                                    .justify_between()
                                                                    .text_size(px(13.0)),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(Look::new().font_weight(
                                                                        FontWeight::MEDIUM,
                                                                    ))
                                                                    .child("Price per night"),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(Look::new().tabular())
                                                                    .child(format!(
                                                                        "Up to ${top_price}"
                                                                    )),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .mb_3()
                                                                    .flex()
                                                                    .h(rems(3.5))
                                                                    .items_end()
                                                                    .gap_0p5(),
                                                            )
                                                            .data("aria-hidden", true)
                                                            .children(bars().into_iter().map(
                                                                |(end, count)| {
                                                                    div()
                                                                        .id(end.to_string())
                                                                        .look(cn([
                                                                        cn([
                                                                            bar_look(),
                                                                            bar_tone_of(
                                                                                end <= top_price,
                                                                            ),
                                                                        ]),
                                                                        bar_style_of(count),
                                                                    ]))
                                                                },
                                                            )),
                                                    )
                                                    .child(
                                                        Slider::new()
                                                            .value(vec![f64::from(top_price)])
                                                            .min(f64::from(LOWEST_PRICE))
                                                            .max(f64::from(TOP_PRICE))
                                                            .step(f64::from(PRICE_STEP))
                                                            .thumb_labels(vec![
                                                                "Highest price per night"
                                                                    .to_string(),
                                                            ])
                                                            .on_value_change({
                                                                let draft = draft.clone();
                                                                move |values: Vec<f64>| {
                                                                    draft.write().top_price =
                                                                        price_from(&values);
                                                                }
                                                            }),
                                                    ),
                                            )
                                            .child(
                                                html::label()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .items_center()
                                                            .justify_between()
                                                            .gap_3()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child("Has a kitchen")
                                                    .child(
                                                        Switch::new()
                                                            .checked(draft.read().needs_kitchen)
                                                            .on_checked_change({
                                                                let draft = draft.clone();
                                                                move |next: bool| {
                                                                    draft.write().needs_kitchen =
                                                                        next
                                                                }
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        DrawerFooter::new()
                                            .child(
                                                DrawerClose::new()
                                                    .look(button_variants(
                                                        ButtonVariant::Default,
                                                        ButtonSize::Lg,
                                                    ))
                                                    .disabled(found == 0)
                                                    .on_click({
                                                        let applied = applied.clone();
                                                        let draft = draft.clone();
                                                        move |_| applied.set(draft.cloned())
                                                    })
                                                    .child(show_label_of(found)),
                                            )
                                            .child(
                                                Button::new()
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Lg)
                                                    .disabled(draft.read().count() == 0)
                                                    .on_click(move |_| draft.set(Filters::new()))
                                                    .child("Clear the filters"),
                                            ),
                                    ),
                            ),
                    ),
            )
            .when(is_empty, |parent| {
                parent.child(
                    EmptyState::new()
                        .title("No stay matches")
                        .icon(HomeIcon::new().into_any_element())
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_| applied.set(Filters::new()))
                                .child("Clear the filters"),
                        ),
                )
            })
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .grid()
                            .max_h_72()
                            .grid_cols(2)
                            .gap_3()
                            .overflow_y_scroll()
                            .focus_visible(|look| {
                                look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset()
                            }),
                    )
                    .role(Role::List)
                    .tabindex(0)
                    .aria_label("Stays")
                    .children(results.into_iter().map(|stay| {
                        div()
                            .id(stay.name)
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .transition(Moves::OPACITY, 200, Curve::Default)
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .child(
                                MeshTile::new()
                                    .look(Look::new().h_20().w_full().rounded(theme().radius_lg))
                                    .seed(stay.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mt_1p5()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(stay.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(format!("{}, ${} a night", stay.kind, stay.price)),
                            )
                    })),
            )
    }
}
