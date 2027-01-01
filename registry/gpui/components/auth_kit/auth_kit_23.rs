use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{ChevronRightIcon, SignatureIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::auth_card::{AuthCard, AuthHead, StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::qr_code::QrCode;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const SIGN_MS: u64 = 1500;

const ADDRESS: &str = "7Fq2wL9xKd3TzVb8";

const SHORT_ADDRESS: &str = "7Fq2...zVb8";

fn wallet_row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn message_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .rounded(theme().radius_lg)
        .p_4()
        .font_family(MONO)
        .text_xs()
        .line_height(rems(1.25))
        .whitespace_normal()
}

#[derive(Clone)]
struct Wallet {
    name: &'static str,
    detail: &'static str,
    is_on_phone: bool,
}

const WALLETS: [Wallet; 3] = [
    Wallet {
        name: "Marrowgate",
        detail: "Found in this browser",
        is_on_phone: false,
    },
    Wallet {
        name: "Kestrel Vault",
        detail: "On your phone",
        is_on_phone: true,
    },
    Wallet {
        name: "Palisade Key",
        detail: "On a hardware key",
        is_on_phone: false,
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Wallets,
    Connect(usize),
    Sign(usize),
    Refused(usize),
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Wallets => "wallets",
        Step::Connect(_) => "connect",
        Step::Sign(_) => "sign",
        Step::Refused(_) => "refused",
        Step::Done => "done",
    }
}

fn first_step_of(index: usize) -> Step {
    if WALLETS[index].is_on_phone {
        return Step::Connect(index);
    }
    Step::Sign(index)
}

fn pairing_link_of(index: usize) -> String {
    let name = WALLETS[index].name;
    let slug = name.to_lowercase().replace(' ', "-");
    format!("wallet:{slug}?app=halden.example&session=4d1e9a70c25b")
}

fn message_text() -> String {
    format!(
        "halden.example asks you to sign in\n\nAccount {ADDRESS}\nRequest 4d1e-9a70\n\nThis moves no money and costs nothing."
    )
}

struct WalletRow {
    key: Key,
    index: usize,
    on_pick: EventHandler<usize>,
}

component!(WalletRow);

impl WalletRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(usize) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for WalletRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { index, on_pick, .. } = self;

        let wallet = &WALLETS[index];
        div().child(
            html::button()
                .look(cn([wallet_row_look(), focus_ring()]))
                .on_click(move |_| on_pick.call(index))
                .child(MeshTile::new().seed(wallet.name))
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
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(wallet.detail),
                        ),
                )
                .child(
                    ChevronRightIcon::new().look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .size_4()
                            .flex_shrink_0(),
                    ),
                ),
        )
    }
}

pub struct AuthKit23 {
    key: Key,
}

component!(AuthKit23);
ndekoui_gpui::default_new!(AuthKit23);

#[allow(dead_code)]
impl AuthKit23 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit23 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Wallets);
        let is_signing = use_signal(window, cx, || false);
        let finish = {
            let is_signing = is_signing.clone();
            let step = step.clone();
            move || {
                is_signing.set(false);
                step.set(Step::Done);
            }
        };
        use_after(
            window,
            cx,
            {
                let is_signing = is_signing.clone();
                move || *is_signing.read()
            },
            SIGN_MS,
            finish,
        );

        let pick = {
            let step = step.clone();
            move |index: usize| step.set(first_step_of(index))
        };
        let open_wallets = {
            let step = step.clone();
            move |_: ()| step.set(Step::Wallets)
        };
        let sign = {
            let is_signing = is_signing.clone();
            move |_: FormEvent| {
                prevent_default();
                is_signing.set(true);
            }
        };

        let current = step();
        let shown_step = Drawing::new({
            let current = current.clone();
            move || match current {
                Step::Wallets => Roots::new()
                    .child(
                        AuthHead::new()
                            .title("Sign in with a wallet")
                            .child("Your wallet proves who you are. Halden never sees its keys."),
                    )
                    .child(
                        div()
                            .look(Look::new().mx_neg_3().flex().flex_col().gap_0p5())
                            .role(Role::List)
                            .children((0..WALLETS.len()).map(|index| {
                                WalletRow::new()
                                    .key(index)
                                    .index(index)
                                    .on_pick(pick.clone())
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_center()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("The wallets in this preview are made up."),
                    )
                    .into_any_element(),
                Step::Connect(index) => Roots::new()
                    .child(
                        AuthHead::new()
                            .title(format!("Scan with {}", WALLETS[index].name))
                            .child("Open the wallet on your phone and point its camera here."),
                    )
                    .child(
                        QrCode::new()
                            .look(
                                Look::new()
                                    .ring(theme().hairline, theme().border)
                                    .size(rems(13.0))
                                    .self_center(),
                            )
                            .value(pairing_link_of(index))
                            .label(format!(
                                "QR code that connects {} to Halden",
                                WALLETS[index].name
                            )),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                Button::new()
                                    .look(Look::new().w_full())
                                    .r#type("button")
                                    .size(ButtonSize::Lg)
                                    .on_click({
                                        let step = step.clone();
                                        move |_| step.set(Step::Sign(index))
                                    })
                                    .child("Continue as if scanned"),
                            )
                            .child(
                                StepAction::new()
                                    .is_quiet(true)
                                    .on_action(open_wallets.clone())
                                    .child("Choose another wallet"),
                            ),
                    )
                    .into_any_element(),
                Step::Sign(index) => Roots::new()
                    .child(
                        AuthHead::new()
                            .mark(
                                MeshTile::new()
                                    .seed(WALLETS[index].name)
                                    .size(MeshTileSize::Lg)
                                    .into_any_element(),
                            )
                            .title("Sign the message")
                            .child("Connected as ")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_family(MONO),
                                    )
                                    .child(SHORT_ADDRESS),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(SignatureIcon::new().look(Look::new().size_3p5()))
                                    .child("What your wallet will show"),
                            )
                            .child(div().look(message_look()).child(message_text())),
                    )
                    .child(control::form(
                        sign.clone(),
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                SubmitButton::new()
                                    .label("Sign and continue")
                                    .working_label(format!("Waiting for {}", WALLETS[index].name))
                                    .is_working(is_signing()),
                            )
                            .child(
                                StepAction::new()
                                    .is_quiet(true)
                                    .disabled(is_signing())
                                    .on_action({
                                        let step = step.clone();
                                        move |_| step.set(Step::Refused(index))
                                    })
                                    .child("Refuse"),
                            ),
                    ))
                    .into_any_element(),
                Step::Refused(index) => Roots::new()
                    .child(
                        div().look(Look::new()).role(Role::Status).child(
                            AuthHead::new()
                                .mark(
                                    StatusOrb::new()
                                        .tone(StatusOrbTone::Error)
                                        .into_any_element(),
                                )
                                .title("The message was not signed")
                                .child(
                                    "Without a signature we cannot tell that the wallet is yours.",
                                ),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                Button::new()
                                    .look(Look::new().w_full())
                                    .r#type("button")
                                    .size(ButtonSize::Lg)
                                    .on_click({
                                        let step = step.clone();
                                        move |_| step.set(Step::Sign(index))
                                    })
                                    .child("Read the message again"),
                            )
                            .child(
                                StepAction::new()
                                    .is_quiet(true)
                                    .on_action(open_wallets.clone())
                                    .child("Choose another wallet"),
                            ),
                    )
                    .into_any_element(),
                Step::Done => DoneStep::new()
                    .title("Wallet confirmed")
                    .action("Disconnect")
                    .on_action(open_wallets.clone())
                    .child("Signed in as ")
                    .child(
                        div()
                            .look(Look::new().text_color(theme().foreground).font_family(MONO))
                            .child(SHORT_ADDRESS),
                    )
                    .into_any_element(),
            }
        });

        AuthCard::new().child(
            StepSwap::new()
                .step_key(key_of(current))
                .content(move || shown_step.clone()),
        )
    }
}
