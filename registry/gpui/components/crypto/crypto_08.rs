use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{CheckIcon, ClockIcon, LoaderCircleIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::crypto::parts::panel::{Callout, CalloutTone, Panel};
use crate::components::ui::address_text::AddressText;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::progress::Progress;
use crate::components::ui::token_mark::TokenMark;

const TICK_MS: u64 = 650;

const NEEDED: u32 = 12;

const FAILS_AT: u32 = 2;

const TRANSACTION_ID: &str = "txsb37p52788b5f3336w8e6adyh7puh3dxykddn2";

const STAGES: [&str; 3] = ["Signed in your wallet", "Seen by the network", "Confirmed"];

fn dot_look() -> Look {
    Look::new()
        .relative()
        .z(10)
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_xs()
        .line_height(rems(1.0))
        .svg_look(|look| look.size_3p5())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StageState {
    Waiting,
    Current,
    Done,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Tracking {
    ticks: u32,
    has_low_fee: bool,
}

impl Tracking {
    fn is_failed(self) -> bool {
        self.has_low_fee && self.ticks >= FAILS_AT
    }

    fn confirmations(self) -> u32 {
        self.ticks.saturating_sub(1).min(NEEDED)
    }

    fn is_final(self) -> bool {
        self.confirmations() == NEEDED
    }

    fn is_running(self) -> bool {
        !self.is_failed() && !self.is_final()
    }

    fn stage(self) -> usize {
        match self.ticks {
            0 => 1,
            _ => 2,
        }
    }
}

fn stage_state_of(tracking: Tracking, index: usize) -> StageState {
    let current = tracking.stage();
    let is_done = index < current || tracking.is_final();
    if is_done {
        return StageState::Done;
    }
    if index > current {
        return StageState::Waiting;
    }
    if tracking.is_failed() {
        return StageState::Failed;
    }
    StageState::Current
}

fn dot_look_of(state: StageState) -> Look {
    match state {
        StageState::Waiting => Look::new()
            .bg(theme().muted)
            .text_color(theme().muted_foreground),
        StageState::Current => Look::new()
            .bg(theme().primary.opacity(0.1))
            .text_color(theme().primary_ink),
        StageState::Done => Look::new()
            .bg(theme().success.opacity(0.15))
            .text_color(theme().success_foreground),
        StageState::Failed => Look::new()
            .bg(theme().destructive.opacity(0.1))
            .text_color(theme().destructive_ink),
    }
}

fn stage_hint_of(tracking: Tracking, index: usize) -> String {
    let state = stage_state_of(tracking, index);
    match (index, state) {
        (_, StageState::Failed) => "The network dropped it".to_string(),
        (0, _) => "14:02, fee limit $1.24".to_string(),
        (1, StageState::Done) => "14:02, block 8,204,117".to_string(),
        (1, _) => "Waiting for a block".to_string(),
        (_, StageState::Waiting) => "Final after 12 confirmations".to_string(),
        _ => format!("{} of {NEEDED} confirmations", tracking.confirmations()),
    }
}

fn headline_of(tracking: Tracking) -> &'static str {
    if tracking.is_failed() {
        return "This transaction failed";
    }
    if tracking.is_final() {
        return "This transaction is final";
    }
    "On its way"
}

fn progress_of(tracking: Tracking) -> f64 {
    let done = f64::from(tracking.confirmations());
    done / f64::from(NEEDED) * 100.0
}

fn start(has_low_fee: bool) -> Tracking {
    Tracking {
        ticks: 0,
        has_low_fee,
    }
}

fn dot_icon(state: StageState) -> AnyElement {
    match state {
        StageState::Waiting => ClockIcon::new().into_any_element(),
        StageState::Current => LoaderCircleIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element(),
        StageState::Done => CheckIcon::new().into_any_element(),
        StageState::Failed => XIcon::new().into_any_element(),
    }
}

struct StageRow {
    key: Key,
    tracking: Tracking,
    index: usize,
    name: &'static str,
}

component!(StageRow);

impl StageRow {
    #[track_caller]
    pub fn new(tracking: Tracking) -> Self {
        Self {
            key: Key::here(),
            tracking,
            index: 0,
            name: "",
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }
}

impl RenderOnce for StageRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tracking,
            index,
            name,
            ..
        } = self;

        let state = stage_state_of(tracking, index);
        let hint = stage_hint_of(tracking, index);
        div()
            .look(
                Look::new()
                    .group("stage")
                    .relative()
                    .flex()
                    .gap_3()
                    .pb_4()
                    .last(|look| look.pb_0()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().border)
                            .absolute()
                            .left_3()
                            .top_6()
                            .bottom_0()
                            .w_px()
                            .translate_x(relative(-0.5))
                            .group_data("stage", "last", |look| look.hidden()),
                    )
                    .data("aria-hidden", true),
            )
            .child(
                div()
                    .look(cn([dot_look(), dot_look_of(state)]))
                    .data("aria-hidden", true)
                    .child(dot_icon(state)),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().pt_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(name),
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
                            .child(hint),
                    ),
            )
    }
}

pub struct Crypto08 {
    key: Key,
}

component!(Crypto08);
ndekoui_gpui::default_new!(Crypto08);

#[allow(dead_code)]
impl Crypto08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tracking = use_signal(window, cx, || start(false));
        let current = tracking();
        let is_running = current.is_running();

        use_cleanup_effect(window, cx, {
            let tracking = tracking.clone();
            move || {
                let current = tracking();
                if !current.is_running() {
                    return;
                }
                let advance = {
                    let tracking = tracking.clone();
                    move || {
                        let next = Tracking {
                            ticks: current.ticks + 1,
                            ..current
                        };
                        tracking.set(next);
                    }
                };
                let timer = start_timeout(advance, TICK_MS);
                on_cleanup(move || timer.clear());
            }
        });

        Panel::new()
            .title(headline_of(current))
            .hint("2.5 TRN to Studio rent")
            .action(
                TokenMark::new()
                    .seed("TRN")
                    .badge("tarnway")
                    .into_any_element(),
            )
            .child(
                Progress::new()
                    .value(progress_of(current))
                    .aria_label("Confirmations"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(STAGES.into_iter().enumerate().map(|(index, name)| {
                        StageRow::new(current).key(name).index(index).name(name)
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Transaction"),
                    )
                    .child(
                        AddressText::new()
                            .value(TRANSACTION_ID)
                            .copy_label("Copy the transaction id"),
                    ),
            )
            .child(Fold::new().open(current.is_failed()).child(
                Callout::new().tone(CalloutTone::Danger).child(
                    "The fee was too low to be picked up. The amount never left your wallet.",
                ),
            ))
            .child(div().look(Look::new().flex().gap_2()).map(|parent| {
                if current.is_failed() {
                    return parent.child(
                        Button::new()
                            .look(Look::new().flex_1())
                            .on_click(move |_| tracking.set(start(false)))
                            .child("Send again with a normal fee"),
                    );
                }
                parent
                    .child(
                        Button::new()
                            .look(Look::new().flex_1())
                            .variant(ButtonVariant::Outline)
                            .disabled(is_running)
                            .on_click({
                                let tracking = tracking.clone();
                                move |_| tracking.set(start(false))
                            })
                            .child("Replay"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().flex_1())
                            .variant(ButtonVariant::Ghost)
                            .disabled(is_running)
                            .on_click(move |_| tracking.set(start(true)))
                            .child("Replay with a low fee"),
                    )
            }))
            .child(LiveRegion::new().message(headline_of(current)))
    }
}
