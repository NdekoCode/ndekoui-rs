use gpui::{ClickEvent, Empty, Role};
use ndekoui_gpui::icons::{
    Icon, LaptopIcon, LoaderCircleIcon, LogOutIcon, MonitorIcon, SmartphoneIcon, TabletIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::auth_kit::parts::account_kit::{
    AccountPanel, RowText, glyph, icon_tile_look, row_look,
};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

const REVOKE_MS: u64 = 900;

#[derive(Clone, Copy)]
struct Session {
    icon: Icon,
    name: &'static str,
    line: &'static str,
}

const SESSIONS: [Session; 4] = [
    Session {
        icon: MonitorIcon,
        name: "Desktop app on Windows",
        line: "Porto, Portugal. Active 20 minutes ago",
    },
    Session {
        icon: SmartphoneIcon,
        name: "Halden on a phone",
        line: "Porto, Portugal. Active yesterday",
    },
    Session {
        icon: TabletIcon,
        name: "Browser on a tablet",
        line: "Lisbon, Portugal. Active on 14 December",
    },
    Session {
        icon: LaptopIcon,
        name: "Browser on an old laptop",
        line: "Ghent, Belgium. Active on 2 November",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Access {
    Open,
    Revoking,
    Revoked,
}

type Accesses = [Access; SESSIONS.len()];

fn open_count_of(accesses: &Accesses) -> usize {
    let open = accesses.iter().filter(|access| **access != Access::Revoked);
    open.count()
}

fn is_busy(accesses: &Accesses) -> bool {
    accesses.contains(&Access::Revoking)
}

fn all_revoking(accesses: Accesses) -> Accesses {
    accesses.map(|access| match access {
        Access::Open => Access::Revoking,
        other => other,
    })
}

fn all_settled(accesses: Accesses) -> Accesses {
    accesses.map(|access| match access {
        Access::Revoking => Access::Revoked,
        other => other,
    })
}

fn summary_of(open: usize) -> String {
    if open == 0 {
        return "Only this device is signed in".to_string();
    }
    let others = count_of(open, "other device", None);
    format!("This device and {others}")
}

struct SessionRow {
    key: Key,
    index: usize,
    access: Access,
    on_revoke: EventHandler<usize>,
}

component!(SessionRow);

impl SessionRow {
    #[track_caller]
    pub fn new(access: Access) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            access,
            on_revoke: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn on_revoke(mut self, on_revoke: impl Fn(usize) + 'static) -> Self {
        self.on_revoke = Callback::new(on_revoke);
        self
    }
}

impl RenderOnce for SessionRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index,
            access,
            on_revoke,
            ..
        } = self;

        let session = SESSIONS[index];
        let is_revoking = access == Access::Revoking;
        div().child(
            Fold::new().open(access != Access::Revoked).child(
                div()
                    .look(row_look())
                    .child(
                        div()
                            .look(icon_tile_look())
                            .child(glyph(session.icon, Look::new().size_4())),
                    )
                    .child(RowText::new().title(session.name).line(session.line))
                    .child(
                        Button::new()
                            .look(Look::new().rounded(theme().radius_md))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .disabled(is_revoking)
                            .aria_label(format!("Sign out {}", session.name))
                            .on_click(move |_| on_revoke.call(index))
                            .when(is_revoking, |parent| {
                                parent.child(
                                    LoaderCircleIcon::new()
                                        .look(Look::new().size_3p5().animate(Animation::Spin)),
                                )
                            })
                            .child("Sign out"),
                    ),
            ),
        )
    }
}

pub struct AuthKit33 {
    key: Key,
}

component!(AuthKit33);
ndekoui_gpui::default_new!(AuthKit33);

#[allow(dead_code)]
impl AuthKit33 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit33 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let accesses = use_signal(window, cx, || [Access::Open; SESSIONS.len()]);
        let timeouts = use_timeouts(window, cx);
        let current = accesses();
        let open = open_count_of(&current);
        let settle = {
            let accesses = accesses.clone();
            move || {
                let next = all_settled(*accesses.peek());
                accesses.set(next);
            }
        };
        let revoke = {
            let accesses = accesses.clone();
            let settle = settle.clone();
            let timeouts = timeouts.clone();
            move |index: usize| {
                accesses.write()[index] = Access::Revoking;
                timeouts.schedule(settle, REVOKE_MS);
            }
        };
        let revoke_all = move |_: ClickEvent| {
            let next = all_revoking(*accesses.peek());
            accesses.set(next);
            timeouts.schedule(settle, REVOKE_MS);
        };

        AccountPanel::new()
            .look(Look::new().max_w(rems(36.0)))
            .title("Active devices")
            .line(summary_of(open))
            .action(
                if open > 0 {
                    Button::new()
                        .look(Look::new().rounded(theme().radius_md))
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .disabled(is_busy(&current))
                        .on_click(revoke_all)
                        .child(LogOutIcon::new().look(Look::new().size_3p5()))
                        .child("Sign out everywhere else")
                        .into_any_element()
                } else {
                    Empty.into_any_element()
                },
            )
            .child(
                div()
                    .look(
                        cn([row_look(), Look::new().bg(theme().primary.opacity(0.05))]),
                    )
                    .child(div().look(icon_tile_look()).child(LaptopIcon::new()))
                    .child(
                        RowText::new()
                            .title("Browser on a laptop")
                            .line("Porto, Portugal. Active now"),
                    )
                    .child(
                        Badge::new().variant(BadgeVariant::Success).child("This device"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(
                        (0..SESSIONS.len())
                            .map(|index| {
                                SessionRow::new(current[index])
                                    .key(index)
                                    .index(index)
                                    .on_revoke(revoke)
                            }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_4()
                            .py_3()
                            .text_xs()
                            .line_height(rems(1.0))
                            .sm(|look| look.px_5()),
                    )
                    .map(|parent| {
                        if open == 0 {
                            return parent
                                .child("Every other device has to sign in again.");
                        }
                        parent
                            .child(
                                "If you do not recognise a device, sign it out and change your password.",
                            )
                    }),
            )
    }
}
