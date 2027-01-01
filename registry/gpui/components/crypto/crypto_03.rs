use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CoinsIcon, RefreshCwIcon, SearchIcon};
use ndekoui_gpui::prelude::*;

use crate::components::crypto::parts::panel::{EmptyNote, Illustrative, Panel, use_work};
use crate::components::crypto::parts::wallet::{
    TOKENS, Token, change_ink_of, network_of, percent_of, token_amount_of, usd_of, value_of,
};
use crate::components::lib::words::{count_of, noun_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::skeleton::Skeleton;
use crate::components::ui::switch::Switch;
use crate::components::ui::token_mark::TokenMark;

const LOAD_MS: u64 = 900;

const SMALL_BALANCE_USD: f64 = 5.0;

const SKELETON_ROWS: [&str; 4] = ["first", "second", "third", "fourth"];

fn matches_search(token: &Token, search: &str) -> bool {
    let wanted = search.trim().to_lowercase();
    let name = token.name.to_lowercase();
    let symbol = token.symbol.to_lowercase();
    name.contains(&wanted) || symbol.contains(&wanted)
}

fn shown_tokens(search: &str, hides_small: bool) -> Vec<&'static Token> {
    let mut shown: Vec<&'static Token> = TOKENS
        .iter()
        .filter(|token| matches_search(token, search))
        .filter(|token| !hides_small || value_of(token) >= SMALL_BALANCE_USD)
        .collect();
    shown.sort_by(|first, second| value_of(second).total_cmp(&value_of(first)));
    shown
}

fn small_count() -> usize {
    TOKENS
        .iter()
        .filter(|token| value_of(token) < SMALL_BALANCE_USD)
        .count()
}

fn small_hint() -> String {
    let count = small_count();
    let noun = noun_of(count, "token", None);
    format!("{count} {noun} under $5")
}

fn summary_of(shown: &[&'static Token]) -> String {
    let total = shown
        .iter()
        .fold(0.0, |total, token| total + value_of(token));
    let tokens = count_of(shown.len(), "token", None);
    let worth = usd_of(total);
    format!("{tokens}, {worth}")
}

struct TokenRow {
    key: Key,
    token: &'static Token,
}

component!(TokenRow);

impl TokenRow {
    #[track_caller]
    pub fn new(token: &'static Token) -> Self {
        Self {
            key: Key::here(),
            token,
        }
    }
}

impl RenderOnce for TokenRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { token, .. } = self;

        let network = network_of(token.network);
        let worth = usd_of(value_of(token));
        let amount = token_amount_of(token.balance, token.symbol);
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_1()
                    .py_2()
                    .transition(Moves::OPACITY, 200, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .child(TokenMark::new().seed(token.symbol).badge(network.id))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(token.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(network.name),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().items_end().tabular())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(worth),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(amount),
                    ),
            )
            .child(
                div()
                    .look(cn([
                        Look::new()
                            .w(rems(3.5))
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular()
                            .max_sm(|look| look.hidden()),
                        change_ink_of(token.change),
                    ]))
                    .child(percent_of(token.change)),
            )
    }
}

struct LoadingRow {
    key: Key,
}

component!(LoadingRow);

impl LoadingRow {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LoadingRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().items_center().gap_3().px_1().py_2())
            .child(Skeleton::new().look(Look::new().size_8().rounded_full()))
            .child(
                div()
                    .look(Look::new().flex().flex_1().flex_col().gap_1p5())
                    .child(Skeleton::new().look(Look::new().h_3().w_24()))
                    .child(Skeleton::new().look(Look::new().h_2p5().w_16())),
            )
            .child(Skeleton::new().look(Look::new().h_3().w(rems(3.5))))
    }
}

pub struct Crypto03 {
    key: Key,
}

component!(Crypto03);
ndekoui_gpui::default_new!(Crypto03);

#[allow(dead_code)]
impl Crypto03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let search = use_signal(window, cx, String::new);
        let hides_small = use_signal(window, cx, || true);
        let is_loading = use_signal(window, cx, || false);
        let switch_id = use_id(window, cx);
        let shown = shown_tokens(&search(), hides_small());
        let is_empty = shown.is_empty();
        let summary = summary_of(&shown);

        use_work(window, cx, is_loading, LOAD_MS, move || {});

        let clear = {
            let hides_small = hides_small.clone();
            let search = search.clone();
            move |_| {
                search.set(String::new());
                hides_small.set(false);
            }
        };

        Panel::new()
            .title("Tokens")
            .hint(summary.clone())
            .action(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Refresh the balances")
                    .disabled(is_loading())
                    .on_click({
                        let is_loading = is_loading.clone();
                        move |_| is_loading.set(true)
                    })
                    .child(RefreshCwIcon::new().look(Look::new().size_4()))
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        SearchIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .pointer_events_none()
                                .absolute()
                                .left_2p5()
                                .top_1_2()
                                .size_4()
                                .translate_y(relative(-0.5)),
                        ),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().pl_8())
                            .r#type("search")
                            .aria_label("Search a token")
                            .placeholder("Search a token")
                            .value(search())
                            .on_value_change(move |value: String| search.set(value)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        Label::new()
                            .look(Look::new().font_weight(FontWeight::NORMAL))
                            .r#for(switch_id.clone())
                            .child("Hide small balances"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(small_hint()),
                            )
                            .child(
                                Switch::new()
                                    .id(switch_id)
                                    .checked(hides_small())
                                    .on_checked_change(move |next: bool| hides_small.set(next)),
                            ),
                    ),
            )
            .map(|parent| {
                if is_loading() {
                    return parent.child(
                        html::tag()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .aria_busy(true)
                            .aria_label("Loading the balances")
                            .children(
                                SKELETON_ROWS
                                    .into_iter()
                                    .map(|row| LoadingRow::new().key(row)),
                            ),
                    );
                }
                if is_empty {
                    return parent.child(
                        EmptyNote::new()
                            .icon(CoinsIcon::new().into_any_element())
                            .title("No token matches")
                            .hint("Check the spelling, or show the small balances too.")
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .on_click(clear)
                                    .child("Show every token"),
                            ),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col())
                        .role(Role::List)
                        .children(
                            shown
                                .into_iter()
                                .map(|token| TokenRow::new(token).key(token.symbol)),
                        ),
                )
            })
            .child(Illustrative::new().text("Illustrative prices and 24 hour changes"))
            .child(LiveRegion::new().message(summary))
    }
}
