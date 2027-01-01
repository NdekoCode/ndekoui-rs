use gpui::Role;
use ndekoui_gpui::icons::{
    BellIcon, CheckIcon, FileTextIcon, FingerprintIcon, Icon, LoaderCircleIcon, MailIcon,
    ShieldCheckIcon, SmartphoneIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::auth_kit::parts::account_kit::{
    AccountPanel, RowText, enter_look, glyph, icon_tile_look, row_look,
};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const TURN_ON_MS: u64 = 900;

fn group_label_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .px_4()
        .pt_3()
        .pb_1()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .sm(|look| look.px_5())
}

#[derive(Clone, Copy)]
struct Protection {
    icon: Icon,
    title: &'static str,
    benefit: &'static str,
    state: &'static str,
    action: &'static str,
}

const PROTECTIONS: [Protection; 5] = [
    Protection {
        icon: SmartphoneIcon,
        title: "Two-factor sign in",
        benefit: "A stolen password is not enough to get in",
        state: "Codes from your authenticator app",
        action: "Turn on",
    },
    Protection {
        icon: FileTextIcon,
        title: "Recovery codes",
        benefit: "A way back in if you lose your phone",
        state: "10 codes left, created today",
        action: "Create",
    },
    Protection {
        icon: FingerprintIcon,
        title: "Passkey",
        benefit: "Sign in with your finger, nothing to type or leak",
        state: "Work laptop",
        action: "Add",
    },
    Protection {
        icon: MailIcon,
        title: "Recovery email",
        benefit: "Where we write if your main address is lost",
        state: "ines.valcourt@postbox.example",
        action: "Add",
    },
    Protection {
        icon: BellIcon,
        title: "Sign in alerts",
        benefit: "An email when a new device signs in",
        state: "Sent to your main email",
        action: "Turn on",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Power {
    Off,
    Starting,
    On,
}

type Powers = [Power; PROTECTIONS.len()];

const FIRST_POWERS: Powers = [Power::Off, Power::Off, Power::On, Power::On, Power::Off];

fn missing_of(powers: &Powers) -> Vec<usize> {
    let mut indexes: Vec<usize> = (0..powers.len()).collect();
    indexes.retain(|index| powers[*index] != Power::On);
    indexes
}

fn active_of(powers: &Powers) -> Vec<usize> {
    let mut indexes: Vec<usize> = (0..powers.len()).collect();
    indexes.retain(|index| powers[*index] == Power::On);
    indexes
}

fn summary_of(missing: usize) -> String {
    if missing == 0 {
        return "Every protection is on".to_string();
    }
    count_of(missing, "protection is off", Some("protections are off"))
}

fn action_variant_of(is_first: bool) -> ButtonVariant {
    if is_first {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

struct MissingRow {
    key: Key,
    index: usize,
    power: Power,
    is_first: bool,
    on_start: EventHandler<()>,
}

component!(MissingRow);

impl MissingRow {
    #[track_caller]
    pub fn new(power: Power) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            power,
            is_first: false,
            on_start: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn is_first(mut self, is_first: bool) -> Self {
        self.is_first = is_first;
        self
    }

    pub fn on_start(mut self, on_start: impl Fn(()) + 'static) -> Self {
        self.on_start = Callback::new(on_start);
        self
    }
}

impl RenderOnce for MissingRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index,
            power,
            is_first,
            on_start,
            ..
        } = self;

        let protection = PROTECTIONS[index];
        let is_starting = power == Power::Starting;
        div()
            .look(cn([row_look(), enter_look()]))
            .child(
                div()
                    .look(icon_tile_look())
                    .child(glyph(protection.icon, Look::new().size_4())),
            )
            .child(
                RowText::new()
                    .title(protection.title)
                    .line(protection.benefit),
            )
            .child(
                Button::new()
                    .look(Look::new().rounded(theme().radius_md))
                    .variant(action_variant_of(is_first))
                    .size(ButtonSize::Sm)
                    .disabled(is_starting)
                    .aria_label(format!("{} {}", protection.action, protection.title))
                    .on_click(move |_| on_start.call(()))
                    .when(is_starting, |parent| {
                        parent.child(
                            LoaderCircleIcon::new()
                                .look(Look::new().size_3p5().animate(Animation::Spin)),
                        )
                    })
                    .child(protection.action),
            )
    }
}

struct ActiveRow {
    key: Key,
    index: usize,
    on_stop: EventHandler<()>,
}

component!(ActiveRow);

impl ActiveRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            on_stop: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn on_stop(mut self, on_stop: impl Fn(()) + 'static) -> Self {
        self.on_stop = Callback::new(on_stop);
        self
    }
}

impl RenderOnce for ActiveRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { index, on_stop, .. } = self;

        let protection = PROTECTIONS[index];
        div()
            .look(cn([row_look(), enter_look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().success.opacity(0.15))
                            .text_color(theme().success_foreground)
                            .flex()
                            .size_8()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child(CheckIcon::new().look(Look::new().size_4())),
            )
            .child(
                RowText::new()
                    .title(protection.title)
                    .line(protection.state),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .aria_label(format!("Turn off {}", protection.title))
                    .on_click(move |_| on_stop.call(()))
                    .child("Turn off"),
            )
    }
}

pub struct AuthKit47 {
    key: Key,
}

component!(AuthKit47);
ndekoui_gpui::default_new!(AuthKit47);

#[allow(dead_code)]
impl AuthKit47 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit47 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let powers = use_signal(window, cx, || FIRST_POWERS);
        let timeouts = use_timeouts(window, cx);
        let current = powers();
        let missing = missing_of(&current);
        let active = active_of(&current);
        let missing_count = missing.len();
        let has_active = !active.is_empty();
        let start = {
            let powers = powers.clone();
            move |index: usize| {
                powers.write()[index] = Power::Starting;
                timeouts.schedule(
                    {
                        let powers = powers.clone();
                        move || powers.write()[index] = Power::On
                    },
                    TURN_ON_MS,
                );
            }
        };

        AccountPanel::new()
            .look(Look::new().max_w(rems(36.0)))
            .title("Account security")
            .line(summary_of(missing_count))
            .map(|parent| {
                if missing_count == 0 {
                    return parent.child(
                        div()
                            .look(cn([
                                Look::new()
                                    .bg(theme().success.opacity(0.1))
                                    .text_color(theme().success_foreground)
                                    .mx_4()
                                    .mb_1()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .rounded(theme().radius_lg)
                                    .p_3()
                                    .sm(|look| look.mx_5()),
                                enter_look(),
                            ]))
                            .role(Role::Status)
                            .child(
                                ShieldCheckIcon::new().look(Look::new().size_4().flex_shrink_0()),
                            )
                            .child("Nothing left to do. We write to you if that changes."),
                    );
                }
                parent
                    .child(
                        div()
                            .look(group_label_look())
                            .child("To turn on, the most useful first"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .children_look(|look| {
                                        look.not_last(|look| {
                                            look.border_b(theme().hairline)
                                                .border_color(theme().border)
                                        })
                                    })
                                    .flex()
                                    .flex_col(),
                            )
                            .role(Role::List)
                            .children(missing.into_iter().enumerate().map(|(position, index)| {
                                MissingRow::new(current[index])
                                    .key(index)
                                    .index(index)
                                    .is_first(position == 0)
                                    .on_start({
                                        let start = start;
                                        move |_: ()| start(index)
                                    })
                            })),
                    )
            })
            .when(has_active, |parent| {
                parent
                    .child(div().look(group_label_look()).child("On"))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .children_look(|look| {
                                        look.not_last(|look| {
                                            look.border_b(theme().hairline)
                                                .border_color(theme().border)
                                        })
                                    })
                                    .flex()
                                    .flex_col()
                                    .pb_1(),
                            )
                            .role(Role::List)
                            .children(active.into_iter().map(|index| {
                                ActiveRow::new().key(index).index(index).on_stop({
                                    let powers = powers.clone();
                                    move |_: ()| powers.write()[index] = Power::Off
                                })
                            })),
                    )
            })
    }
}
