use std::f64::consts::{PI, TAU};

use gpui::{Bounds, PathBuilder, Point, canvas, point};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronRightIcon, UnlinkIcon, WalletIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::add_circle;
use ndekoui_gpui::time::now_ms;

use crate::components::crypto::parts::panel::{Callout, CalloutTone, link_row_look, use_work};
use crate::components::crypto::parts::wallet::WALLET_ADDRESS;
use crate::components::ui::address_text::{AddressText, short_address_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

const CONNECT_MS: u64 = 1300;

const RING_WIDTH: Pixels = px(2.0);

const TURN_MS: f64 = 1000.0;

fn tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .flex()
        .size_9()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

#[derive(Debug, PartialEq)]
struct Wallet {
    id: &'static str,
    name: &'static str,
    hint: &'static str,
    is_locked: bool,
}

static WALLETS: [Wallet; 4] = [
    Wallet {
        id: "alder",
        name: "Alder",
        hint: "Found in this browser",
        is_locked: false,
    },
    Wallet {
        id: "pocketfern",
        name: "Pocketfern",
        hint: "Opens on your phone",
        is_locked: false,
    },
    Wallet {
        id: "stonekey",
        name: "Stonekey",
        hint: "Hardware key, plug it in first",
        is_locked: true,
    },
    Wallet {
        id: "harbor-vault",
        name: "Harbor vault",
        hint: "Shared wallet for a team",
        is_locked: false,
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Choosing,
    Asking(&'static Wallet),
    Refused(&'static Wallet),
    Connected(&'static Wallet),
}

fn stage_after(wallet: &'static Wallet, attempts: u32) -> Stage {
    let is_refused = wallet.is_locked && attempts < 2;
    if is_refused {
        return Stage::Refused(wallet);
    }
    Stage::Connected(wallet)
}

fn title_of(stage: Stage) -> String {
    match stage {
        Stage::Choosing => "Connect a wallet".to_string(),
        Stage::Asking(wallet) => format!("Waiting for {}", wallet.name),
        Stage::Refused(wallet) => format!("{} did not answer", wallet.name),
        Stage::Connected(wallet) => format!("{} is connected", wallet.name),
    }
}

fn text_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Choosing => {
            "The app sees your address and balances. It cannot move anything without your approval."
        }
        Stage::Asking(_) => "Approve the request in your wallet. This window follows on its own.",
        Stage::Refused(_) => "The device is locked. Unlock it, keep it plugged in, then ask again.",
        Stage::Connected(_) => "Each payment or signature will still ask for your approval.",
    }
}

fn wallet_of(stage: Stage) -> Option<&'static Wallet> {
    match stage {
        Stage::Choosing => None,
        Stage::Asking(wallet) | Stage::Refused(wallet) | Stage::Connected(wallet) => Some(wallet),
    }
}

fn trigger_look() -> Look {
    button_variants(ButtonVariant::Outline, ButtonSize::Lg)
}

fn on_circle(center: Point<Pixels>, radius: Pixels, angle: f64) -> Point<Pixels> {
    let across = radius * angle.cos() as f32;
    let down = radius * angle.sin() as f32;
    point(center.x + across, center.y + down)
}

/// A quiet ring with one lit quarter that turns.
fn paint_waiting_ring(bounds: Bounds<Pixels>, window: &mut Window) {
    let center = bounds.center();
    let radius = bounds.size.width / 2.0 - RING_WIDTH / 2.0;
    let mut ring = PathBuilder::stroke(RING_WIDTH);
    add_circle(&mut ring, center, radius);
    if let Ok(ring) = ring.build() {
        window.paint_path(ring, theme().foreground.opacity(0.1));
    }
    let turned = (now_ms() % TURN_MS) / TURN_MS * TAU;
    let start = turned - 3.0 * PI / 4.0;
    let end = start + PI / 2.0;
    let mut lit = PathBuilder::stroke(RING_WIDTH);
    lit.move_to(on_circle(center, radius, start));
    let to = on_circle(center, radius, end);
    lit.arc_to(point(radius, radius), px(0.0), false, true, to);
    if let Ok(lit) = lit.build() {
        window.paint_path(lit, theme().primary);
    }
    window.request_animation_frame();
}

fn waiting_ring() -> impl IntoElement {
    let ring = canvas(
        |_, _, _| (),
        |bounds, (), window, _| paint_waiting_ring(bounds, window),
    );
    let around = px(-8.0);
    ring.absolute()
        .top(around)
        .right(around)
        .bottom(around)
        .left(around)
}

fn choosing(pick: impl Fn(&'static Wallet) + Copy + 'static) -> AnyElement {
    let rows = WALLETS.iter().map(move |wallet| {
        html::button()
            .key(wallet.id)
            .look(link_row_look())
            .on_click(move |_| pick(wallet))
            .child(
                div()
                    .look(tile_look())
                    .child(TokenMark::new().seed(wallet.id).size(TokenMarkSize::Sm)),
            )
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
                            .child(wallet.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs(),
                            )
                            .child(wallet.hint),
                    ),
            )
            .child(
                ChevronRightIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .size_4()
                        .flex_shrink_0(),
                ),
            )
    });
    div()
        .look(Look::new().mx(px(-10.0)).flex().flex_col().gap_0p5())
        .children(rows)
        .into_any_element()
}

fn asking(wallet: &'static Wallet, start_over: impl Fn() + 'static) -> AnyElement {
    div()
        .look(Look::new().flex().flex_col().items_center().gap_4().py_3())
        .child(
            div()
                .look(
                    Look::new()
                        .relative()
                        .flex()
                        .items_center()
                        .justify_center(),
                )
                .child(TokenMark::new().seed(wallet.id).size(TokenMarkSize::Lg))
                .child(waiting_ring()),
        )
        .child(
            Button::new()
                .variant(ButtonVariant::Ghost)
                .on_click(move |_| start_over())
                .child("Cancel the request"),
        )
        .into_any_element()
}

fn connected(
    wallet: &'static Wallet,
    start_over: impl Fn() + 'static,
    close: impl Fn() + 'static,
) -> AnyElement {
    let account = Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3();
    let footer = DialogFooter::new()
        .child(
            Button::new()
                .variant(ButtonVariant::Outline)
                .on_click(move |_| start_over())
                .child(UnlinkIcon::new())
                .child("Disconnect"),
        )
        .child(
            Button::new()
                .on_click(move |_| close())
                .child("Go to the app"),
        );
    div()
        .look(Look::new().flex().flex_col().gap_4())
        .child(
            div()
                .look(account)
                .child(TokenMark::new().seed(wallet.id))
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Main account"),
                        )
                        .child(
                            AddressText::new()
                                .value(WALLET_ADDRESS)
                                .look(Look::new().ml(px(-4.0))),
                        ),
                ),
        )
        .child(footer)
        .into_any_element()
}

fn refused(ask_again: impl Fn() + 'static, start_over: impl Fn() + 'static) -> AnyElement {
    let footer = DialogFooter::new()
        .child(
            Button::new()
                .variant(ButtonVariant::Outline)
                .on_click(move |_| start_over())
                .child("Choose another wallet"),
        )
        .child(
            Button::new()
                .on_click(move |_| ask_again())
                .child("Ask again"),
        );
    div()
        .look(Look::new().flex().flex_col().gap_4())
        .child(
            Callout::new()
                .tone(CalloutTone::Danger)
                .child("No connection was made and nothing was shared."),
        )
        .child(footer)
        .into_any_element()
}

pub struct Crypto01 {
    key: Key,
}

component!(Crypto01);
ndekoui_gpui::default_new!(Crypto01);

impl Crypto01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let stage = use_signal(window, cx, || Stage::Choosing);
        let attempts = use_signal(window, cx, || 0_u32);
        let is_asking = use_signal(window, cx, || false);
        let current = stage.get();
        let title = title_of(current);
        let is_connected = matches!(current, Stage::Connected(_));

        use_work(window, cx, is_asking, CONNECT_MS, move || {
            let Some(wallet) = wallet_of(stage.get()) else {
                return;
            };
            stage.set(stage_after(wallet, attempts.get()));
        });

        let ask = move |wallet: &'static Wallet| {
            attempts.with_mut(|attempts| *attempts += 1);
            stage.set(Stage::Asking(wallet));
            is_asking.set(true);
        };
        let start_over = move || {
            is_asking.set(false);
            attempts.set(0);
            stage.set(Stage::Choosing);
        };
        let change_open = move |next: bool| {
            is_open.set(next);
            let is_done = matches!(stage.get(), Stage::Connected(_));
            let should_reset = !next && !is_done;
            if should_reset {
                start_over();
            }
        };

        let mut trigger = DialogTrigger::new().look(trigger_look());
        if is_connected {
            let dot = Look::new().bg(theme().success).size_2().rounded_full();
            let address = Look::new().font_family(MONO);
            trigger = trigger
                .child(div().look(dot))
                .child(div().look(address).child(short_address_of(WALLET_ADDRESS)));
        } else {
            trigger = trigger.child(WalletIcon::new()).child("Connect wallet");
        }
        let body = match current {
            Stage::Choosing => choosing(ask),
            Stage::Asking(wallet) => asking(wallet, start_over),
            Stage::Refused(wallet) => refused(move || ask(wallet), start_over),
            Stage::Connected(wallet) => connected(wallet, start_over, move || is_open.set(false)),
        };

        Dialog::new()
            .open(is_open.get())
            .on_open_change(change_open)
            .child(trigger)
            .child(
                DialogContent::new()
                    .look(Look::new().max_w_96())
                    .child(
                        DialogHeader::new()
                            .child(DialogTitle::new().child(title.clone()))
                            .child(DialogDescription::new().child(text_of(current))),
                    )
                    .child(body)
                    .child(LiveRegion::new().message(title)),
            )
    }
}
