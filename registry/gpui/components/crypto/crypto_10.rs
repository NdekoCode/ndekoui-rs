use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, ChevronDownIcon, LoaderCircleIcon};
use ndekoui_gpui::prelude::*;

use crate::components::crypto::parts::panel::{picked_row_of, use_work};
use crate::components::crypto::parts::wallet::{NETWORKS, Network, minutes_of, network_of, usd_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

const SWITCH_MS: u64 = 800;

const UNREACHABLE: &str = "quorin";

fn speed_words_of(network: &Network) -> String {
    let fee = usd_of(network.fee_usd);
    let wait = minutes_of(network.minutes);
    format!("{wait}, fee near {fee}")
}

fn error_words_of(id: &str) -> String {
    let network = network_of(id);
    format!(
        "{} does not answer. You are still on the previous network.",
        network.name
    )
}

fn can_reach(id: &str, attempts: u32) -> bool {
    id != UNREACHABLE || attempts > 1
}

struct NetworkRow {
    key: Key,
    network: &'static Network,
    is_current: bool,
    is_joining: bool,
    on_pick: EventHandler<&'static str>,
}

component!(NetworkRow);

impl NetworkRow {
    #[track_caller]
    pub fn new(network: &'static Network) -> Self {
        Self {
            key: Key::here(),
            network,
            is_current: false,
            is_joining: false,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn is_current(mut self, is_current: bool) -> Self {
        self.is_current = is_current;
        self
    }

    pub fn is_joining(mut self, is_joining: bool) -> Self {
        self.is_joining = is_joining;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for NetworkRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            network,
            is_current,
            is_joining,
            on_pick,
            ..
        } = self;

        html::button()
            .look(picked_row_of(is_current))
            .aria_pressed(is_current)
            .on_click({
                let network = network.clone();
                move |_| on_pick.call(network.id)
            })
            .child(TokenMark::new().seed(network.id))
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
                            .child(network.name),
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
                            .child(speed_words_of(network)),
                    ),
            )
            .map(|parent| {
                if is_joining {
                    return parent.child(
                        LoaderCircleIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_4()
                                .animate(Animation::Spin),
                        ),
                    );
                }
                if is_current {
                    return parent.child(
                        CheckIcon::new().look(Look::new().text_color(theme().primary_ink).size_4()),
                    );
                }
                parent
            })
    }
}

pub struct Crypto10 {
    key: Key,
}

component!(Crypto10);
ndekoui_gpui::default_new!(Crypto10);

#[allow(dead_code)]
impl Crypto10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let current = use_signal(window, cx, || "tarnway");
        let wanted = use_signal(window, cx, || "tarnway");
        let attempts = use_signal(window, cx, || 0_u32);
        let is_joining = use_signal(window, cx, || false);
        let has_failed = use_signal(window, cx, || false);
        let network = network_of(current());

        use_work(window, cx, is_joining, SWITCH_MS, {
            let attempts = attempts.clone();
            let current = current.clone();
            let has_failed = has_failed.clone();
            let is_open = is_open.clone();
            let wanted = wanted.clone();
            move || {
                if !can_reach(wanted(), attempts()) {
                    has_failed.set(true);
                    return;
                }
                attempts.set(0);
                current.set(wanted());
                is_open.set(false);
            }
        });

        let join = {
            let has_failed = has_failed.clone();
            let is_joining = is_joining.clone();
            let wanted = wanted.clone();
            move |id: &'static str| {
                let is_new = id != wanted();
                if is_new {
                    attempts.set(0);
                }
                *attempts.write() += 1;
                wanted.set(id);
                has_failed.set(false);
                is_joining.set(true);
            }
        };

        Popover::new()
            .open(is_open())
            .on_open_change(move |(next, _): (bool, OpenChangeReason)| is_open.set(next))
            .child(
                PopoverTrigger::new()
                    .look(button_variants(ButtonVariant::Outline, ButtonSize::Lg))
                    .aria_label(format!("Network: {}", network.name))
                    .child(TokenMark::new().seed(network.id).size(TokenMarkSize::Sm))
                    .child(
                        div()
                            .look(Look::new().max_w_40().truncate())
                            .child(network.name),
                    )
                    .child(
                        ChevronDownIcon::new()
                            .look(Look::new().text_color(theme().muted_foreground).size_4()),
                    ),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().w_72().max_w(vw(100.0) + px(-32.0)).p_1p5())
                    .align(Align::Start)
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .children(NETWORKS.iter().map(|network| {
                                NetworkRow::new(network)
                                    .key(network.id)
                                    .is_current(network.id == current())
                                    .is_joining(is_joining() && network.id == wanted())
                                    .on_pick({
                                        let join = join.clone();
                                        move |id: &'static str| join(id)
                                    })
                            })),
                    )
                    .child(
                        Fold::new().open(has_failed()).child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().destructive.opacity(0.1))
                                        .text_color(theme().destructive_ink)
                                        .mt_1p5()
                                        .flex()
                                        .flex_col()
                                        .items_start()
                                        .gap_2()
                                        .rounded(theme().radius_lg)
                                        .p_3()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .role(Role::Alert)
                                .child(div().child(error_words_of(wanted())))
                                .child(
                                    Button::new()
                                        .look(Look::new().rounded(theme().radius_md))
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_| join(wanted()))
                                        .child("Try again"),
                                ),
                        ),
                    ),
            )
    }
}
