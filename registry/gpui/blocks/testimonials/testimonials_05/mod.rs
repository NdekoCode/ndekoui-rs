pub mod data;
pub mod featured_result;
pub mod wall_card;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::icons::TrendingUpIcon;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;

use self::data::{CUSTOMERS, SECTION};
use self::featured_result::FeaturedResult;
use self::wall_card::WallCard;

const FEATURE_MS: i32 = 6200;

fn index_after(index: usize) -> usize {
    let next = index + 1;
    next % CUSTOMERS.len()
}

fn rotation() -> Vec<usize> {
    (0..CUSTOMERS.len())
        .map(index_after)
        .collect::<Vec<usize>>()
}

fn spoken_feature_of(index: usize) -> String {
    format!(
        "Featured: {}, {}% {}",
        CUSTOMERS[index].company, CUSTOMERS[index].result.percent, CUSTOMERS[index].result.label
    )
}

pub struct Testimonials05 {
    key: Key,
}

component!(Testimonials05);
ndekoui_gpui::default_new!(Testimonials05);

#[allow(dead_code)]
impl Testimonials05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Testimonials05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let featured_index = use_signal(window, cx, || 0);
        let has_changed = use_signal(window, cx, || false);
        let is_reading = use_signal(window, cx, || false);
        let message = use_signal(window, cx, || "".to_string());
        let (pressed, press) = use_press::<String>(window, cx);
        let featured = &CUSTOMERS[featured_index()];
        let feature = {
            let featured_index = featured_index.clone();
            let has_changed = has_changed.clone();
            move |index: usize| {
                featured_index.set(index);
                has_changed.set(true);
            }
        };
        let feature_by_person = {
            let feature = feature.clone();
            let message = message.clone();
            move |customer_id: &str| {
                let index = CUSTOMERS
                    .iter()
                    .position(|customer| customer.id == customer_id)
                    .map_or(-1, |index| index as i32);
                feature(usize::try_from(index).unwrap_or_default());
                message.set(spoken_feature_of(
                    usize::try_from(index).unwrap_or_default(),
                ));
            }
        };
        let hold_while_reading = {
            let is_reading = is_reading.clone();
            move |event: PointerEvent| {
                if event.pointer_type() == "mouse" {
                    is_reading.set(true);
                }
            }
        };
        let stop_reading = {
            let is_reading = is_reading.clone();
            move |_| is_reading.set(false)
        };
        let autoplay = use_autoplay(
            window,
            cx,
            rotation()
                .iter()
                .flat_map(|&index| {
                    [
                        AutoplayStep::new(f64::from(FEATURE_MS), {
                            let index = index.clone();
                            let press = press.clone();
                            move || press.call(CUSTOMERS[index].id.to_string())
                        }),
                        AutoplayStep::new(PRESS_LEAD_MS as f64, {
                            let feature = feature.clone();
                            move || feature(index)
                        }),
                    ]
                })
                .collect::<Vec<_>>(),
            AutoplayOptions::new()
                .loop_after(f64::from(0))
                .enabled(!is_reading()),
        );
        let position = featured_index() as i32;
        let is_streamed = has_changed();
        div()
            .look(Look::new().container())
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_10()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24())
                            .at_container(px(1024.0), |look| look.px_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_end()
                                    .justify_between()
                                    .gap_x_6()
                                    .gap_y_4(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().primary_ink)
                                                    .flex()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(TrendingUpIcon::new().look(Look::new().size_4()))
                                            .child(SECTION.label),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_2xl()
                                                    .line_height(rems(2.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance()
                                                    .at_container(px(672.0), |look| {
                                                        look.text_3xl().line_height(rems(2.25))
                                                    }),
                                            )
                                            .child(SECTION.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_base()
                                                    .line_height(rems(1.5)),
                                            )
                                            .child(SECTION.lead),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                                    .child(
                                        Badge::new()
                                            .variant(BadgeVariant::Secondary)
                                            .child("Sample quotes"),
                                    )
                                    .child(
                                        Badge::new()
                                            .variant(BadgeVariant::Secondary)
                                            .child("Illustrative figures"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                html::tag()
                                    .on_pointer_enter(hold_while_reading)
                                    .on_pointer_leave(stop_reading)
                                    .child(
                                        FeaturedResult::new(featured)
                                            .position(position)
                                            .is_streamed(is_streamed),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .grid()
                                            .gap_3()
                                            .at_container(px(576.0), |look| look.grid_cols(2))
                                            .at_container(px(896.0), |look| look.grid_cols(3)),
                                    )
                                    .role(Role::List)
                                    .children((0..).zip(CUSTOMERS.iter()).map(
                                        |(index, customer)| {
                                            div().id(customer.id).child(
                                                WallCard::new(customer)
                                                    .is_featured(index == featured_index() as i32)
                                                    .is_pressed(
                                                        pressed().as_deref() == Some(customer.id),
                                                    )
                                                    .on_feature(feature_by_person),
                                            )
                                        },
                                    )),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message()))
            .child(autoplay.probe())
    }
}
