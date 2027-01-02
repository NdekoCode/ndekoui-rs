use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::resizable::{
    PanelLayout, PanelRule, ResizableGroup, ResizableHandle, ResizablePanel, use_panels,
};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(36.0))
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn part_look() -> Look {
    Look::new()
        .flex()
        .h_full()
        .min_w_0()
        .flex_col()
        .justify_between()
        .p_2p5()
        .transition(Moves::OPACITY, 150, Curve::Default)
}

const YEARLY: f64 = 48_000.0;

const PANELS: [PanelRule; 4] = [
    PanelRule::new(40.0).min(8.0),
    PanelRule::new(25.0).min(8.0),
    PanelRule::new(20.0).min(8.0),
    PanelRule::new(15.0).min(8.0),
];

#[derive(Clone, Copy, Debug)]
struct Share {
    name: &'static str,
    handle: &'static str,
    tint: fn() -> Look,
    buys: f64,
    single: &'static str,
    unit: &'static str,
}

const SHARES: [Share; 4] = [
    Share {
        name: "Stage",
        handle: "Between stage and artists",
        tint: || Look::new().bg(theme().series_1.opacity(0.22)),
        buys: 1_600.0,
        single: "evening of stage hire",
        unit: "evenings of stage hire",
    },
    Share {
        name: "Artists",
        handle: "Between artists and print",
        tint: || Look::new().bg(theme().series_2.opacity(0.22)),
        buys: 750.0,
        single: "artist fee",
        unit: "artist fees",
    },
    Share {
        name: "Print",
        handle: "Between print and reserve",
        tint: || Look::new().bg(theme().series_3.opacity(0.22)),
        buys: 2.0,
        single: "printed programme",
        unit: "printed programmes",
    },
    Share {
        name: "Reserve",
        handle: "",
        tint: || Look::new().bg(theme().series_4.opacity(0.22)),
        buys: 4_000.0,
        single: "month of running costs",
        unit: "months of running costs",
    },
];

fn amount_of(layout: PanelLayout, index: usize) -> f64 {
    let exact = YEARLY * layout.size_of(index) / 100.0;
    (exact / 100.0).round() * 100.0
}

fn money_of(amount: f64) -> String {
    let whole = amount as u32;
    let thousands = whole / 1000;
    let rest = whole % 1000;
    if thousands == 0 {
        return format!("${rest}");
    }
    format!("${thousands},{rest:03}")
}

fn buys_text_of(share: Share, amount: f64) -> String {
    let count = (amount / share.buys).floor();
    if count == 1.0 {
        return format!("1 {}", share.single);
    }
    format!("{count} {}", share.unit)
}

fn percent_text_of(size: f64) -> String {
    let rounded = size.round();
    format!("{rounded}%")
}

pub struct Resizable04 {
    key: Key,
}

component!(Resizable04);
ndekoui_gpui::default_new!(Resizable04);

#[allow(dead_code)]
impl Resizable04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Resizable04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layout = use_panels(window, cx, &PANELS);
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Festival budget")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Split the festival budget"),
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
                            .child(format!("{}, illustrative", money_of(YEARLY))),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .h_24()
                            .overflow_hidden()
                            .rounded(theme().radius_lg),
                    )
                    .child(ResizableGroup::new().layout(layout).children(
                        SHARES.into_iter().enumerate().flat_map(|(index, share)| {
                            Roots::new()
                                .child(
                                    ResizablePanel::new().key(share.name).index(index).child(
                                        div()
                                            .look(cn([part_look(), (share.tint)()]))
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(share.name),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .tabular(),
                                                    )
                                                    .child(percent_text_of(layout.size_of(index))),
                                            ),
                                    ),
                                )
                                .when(index + 1 < SHARES.len(), |parent| {
                                    parent.child(
                                        ResizableHandle::new()
                                            .index(index)
                                            .label(share.handle)
                                            .with_grip(true),
                                    )
                                })
                        }),
                    )),
            )
            .child(div().look(Look::new().flex().flex_col().gap_2()).children(
                SHARES.into_iter().enumerate().map(|(index, share)| {
                    div()
                        .id(share.name)
                        .look(
                            Look::new()
                                .flex()
                                .items_baseline()
                                .gap_3()
                                .text_size(px(13.0)),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .w_16()
                                        .flex_shrink_0()
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(share.name),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .min_w_0()
                                        .flex_1()
                                        .truncate()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(buys_text_of(share, amount_of(layout, index))),
                        )
                        .child(
                            div()
                                .look(Look::new().tabular())
                                .child(money_of(amount_of(layout, index))),
                        )
                }),
            ))
            .child(SplitActions::new(layout))
    }
}

struct SplitActions {
    key: Key,
    layout: PanelLayout,
}

component!(SplitActions);

impl SplitActions {
    #[track_caller]
    pub fn new(layout: PanelLayout) -> Self {
        Self {
            key: Key::here(),
            layout,
        }
    }
}

impl RenderOnce for SplitActions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { layout, .. } = self;

        let saved_sizes = use_signal(window, cx, Vec::<f64>::new);
        let sizes: Vec<f64> = (0..SHARES.len())
            .map(|index| layout.size_of(index))
            .collect();
        let is_current = *saved_sizes.read() == sizes;
        let status = status_of(is_current);
        let save = move |_: ClickEvent| saved_sizes.set(sizes.clone());
        div()
            .look(Look::new().flex().flex_wrap().items_center().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(status),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .on_click(move |_| layout.reset())
                    .child("Start over"),
            )
            .child(
                Button::new()
                    .disabled(is_current)
                    .on_click(save)
                    .child("Save this split"),
            )
    }
}

fn status_of(is_current: bool) -> &'static str {
    if is_current {
        return "This split is saved.";
    }
    "Drag a line to move money from one part to the next."
}
