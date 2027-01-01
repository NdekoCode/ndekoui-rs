use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::crypto::parts::panel::{Illustrative, Panel, link_row_look};
use crate::components::crypto::parts::wallet::{
    MONEY, NETWORKS, TOKENS, Token, token_amount_of, usd_of, value_of,
};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

const SERIES: [fn() -> Look; 4] = [
    || Look::new().bg(theme().series_1),
    || Look::new().bg(theme().series_2),
    || Look::new().bg(theme().series_3),
    || Look::new().bg(theme().series_4),
];

fn segment_look() -> Look {
    Look::new()
        .h_full()
        .min_w_1()
        .cursor_pointer()
        .rounded(theme().radius_sm)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("dimmed", |look| look.opacity(0.3))
}

fn dot_look() -> Look {
    Look::new().size_2p5().flex_shrink_0().rounded(px(3.0))
}

fn tokens_on(id: &str) -> Vec<&'static Token> {
    TOKENS.iter().filter(|token| token.network == id).collect()
}

fn total_on(id: &str) -> f64 {
    tokens_on(id).iter().map(|token| value_of(token)).sum()
}

fn total() -> f64 {
    TOKENS.iter().map(value_of).sum()
}

fn share_of(id: &str) -> f64 {
    total_on(id) / total() * 100.0
}

fn share_words_of(id: &str) -> String {
    let share = share_of(id);
    format!("{share:.1}%")
}

fn segment_style_of(index: usize) -> Look {
    let id = NETWORKS[index].id;
    let share = share_of(id);
    let color = (SERIES[index])();
    cn([
        color,
        Look::new().flex_grow(share as f32).flex_basis(px(0.0)),
    ])
}

fn segment_label_of(index: usize) -> String {
    let network = &NETWORKS[index];
    let share = share_words_of(network.id);
    format!("{}, {share}", network.name)
}

fn toggled(open: Option<usize>, index: usize) -> Option<usize> {
    let is_open = open == Some(index);
    if is_open {
        return None;
    }
    Some(index)
}

fn is_dimmed(open: Option<usize>, index: usize) -> bool {
    open.is_some_and(|open| open != index)
}

fn dimmed_of(open: Option<usize>, index: usize) -> Option<&'static str> {
    is_dimmed(open, index).then_some("")
}

fn shown_total_of(open: Option<usize>) -> f64 {
    let Some(index) = open else {
        return total();
    };
    total_on(NETWORKS[index].id)
}

fn shown_words_of(open: Option<usize>) -> String {
    let Some(index) = open else {
        return "On four networks".to_string();
    };
    format!("On {}", NETWORKS[index].name)
}

struct NetworkGroup {
    key: Key,
    index: usize,
    is_open: bool,
    on_toggle: EventHandler<usize>,
}

component!(NetworkGroup);

impl NetworkGroup {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            is_open: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(usize) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for NetworkGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index,
            is_open,
            on_toggle,
            ..
        } = self;

        let network = &NETWORKS[index];
        div()
            .child(
                html::button()
                    .look(link_row_look())
                    .aria_expanded(is_open)
                    .on_click({
                        let index = index.clone();
                        move |_| on_toggle.call(index)
                    })
                    .child(
                        div()
                            .look(cn([dot_look(), (SERIES[index])()]))
                            .data("aria-hidden", true),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(network.name),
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
                            .child(share_words_of(network.id)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .w_20()
                                    .text_right()
                                    .text_size(px(13.0))
                                    .tabular(),
                            )
                            .child(usd_of(total_on(network.id))),
                    )
                    .child(
                        ChevronDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_4()
                                .flex_shrink_0()
                                .transition(Moves::MOVE, 150, Curve::Default)
                                .in_data("aria-expanded", |look| look.rotate(180.0)),
                        ),
                    ),
            )
            .child(
                Fold::new().open(is_open).child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .px_2p5()
                                .pt_1()
                                .pb_3()
                                .pl_8(),
                        )
                        .role(Role::List)
                        .children(tokens_on(network.id).into_iter().map(|token| {
                            div()
                                .id(token.symbol)
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .text_size(px(13.0)),
                                )
                                .child(TokenMark::new().seed(token.symbol).size(TokenMarkSize::Xs))
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().flex_1().truncate())
                                        .child(token.name),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .tabular(),
                                        )
                                        .child(token_amount_of(token.balance, token.symbol)),
                                )
                        })),
                ),
            )
    }
}

pub struct Crypto19 {
    key: Key,
}

component!(Crypto19);
ndekoui_gpui::default_new!(Crypto19);

#[allow(dead_code)]
impl Crypto19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto19 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let opened = use_signal(window, cx, || None::<usize>);
        let toggle = {
            let opened = opened.clone();
            move |index: usize| {
                let next = toggled(opened(), index);
                opened.set(next);
            }
        };

        Panel::new()
            .title("Portfolio by network")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_3xl()
                                    .line_height(rems(2.25))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .value(shown_total_of(opened()))
                            .format(MONEY),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(shown_words_of(opened())),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_8().w_full().gap_1())
                    .role(Role::Group)
                    .aria_label("Share of each network")
                    .children((0..NETWORKS.len()).map(|index| {
                        html::button()
                            .key(index)
                            .look(cn([segment_look(), segment_style_of(index)]))
                            .aria_label(segment_label_of(index))
                            .aria_pressed(opened() == Some(index))
                            .data("dimmed", dimmed_of(opened(), index).is_some())
                            .on_click({
                                let toggle = toggle.clone();
                                move |_| toggle(index)
                            })
                    })),
            )
            .child(
                div()
                    .look(Look::new().mx_neg_2p5().flex().flex_col())
                    .role(Role::List)
                    .children((0..NETWORKS.len()).map(|index| {
                        NetworkGroup::new()
                            .key(index)
                            .index(index)
                            .is_open(opened() == Some(index))
                            .on_toggle({
                                let toggle = toggle.clone();
                                move |index: usize| toggle(index)
                            })
                    })),
            )
            .child(Illustrative::new())
    }
}
