use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{ChevronsUpDownIcon, LoaderCircleIcon, LogOutIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::user_menu::parts::face::{
    Face, FaceStage, face_chevron_look, face_trigger_look, notice,
};

#[derive(Clone)]
struct Account {
    mail: &'static str,
    name: &'static str,
    place: &'static str,
    waiting: u32,
}

static ACCOUNTS: [Account; 3] = [
    Account {
        mail: "naomi@halden.example",
        name: "Naomi Adler",
        place: "Halden",
        waiting: 0,
    },
    Account {
        mail: "orders@harbor.example",
        name: "Harbor Orders",
        place: "Harbor Freight Co",
        waiting: 7,
    },
    Account {
        mail: "naomi@post.example",
        name: "Naomi A.",
        place: "Personal",
        waiting: 1,
    },
];

const SWITCH_MS: u64 = 700;

fn waiting_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
        .rounded_full()
        .px_1p5()
        .text_size(px(11.0))
        .line_height(rems(1.25))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn account_of(mail: &str) -> &'static Account {
    let found = ACCOUNTS.iter().find(|account| account.mail == mail);
    found.unwrap_or(&ACCOUNTS[0])
}

fn hint_of(account: &Account, is_switching: bool) -> &'static str {
    if is_switching {
        return "Switching account";
    }
    account.place
}

struct AccountOption {
    key: Key,
    account: &'static str,
    is_current: bool,
}

component!(AccountOption);

impl AccountOption {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            account: "",
            is_current: false,
        }
    }

    pub fn account(mut self, account: &'static str) -> Self {
        self.account = account;
        self
    }

    pub fn is_current(mut self, is_current: bool) -> Self {
        self.is_current = is_current;
        self
    }
}

impl RenderOnce for AccountOption {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            account,
            is_current,
            ..
        } = self;

        let account = account_of(account);
        let has_waiting = account.waiting > 0 && !is_current;
        DropdownMenuRadioItem::new()
            .look(Look::new().h_11())
            .value(account.mail)
            .close_on_click(true)
            .child(Avatar::new().look(Look::new().size_7()).seed(account.name))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                            .child(account.name),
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
                            .child(account.mail),
                    ),
            )
            .when(has_waiting, |parent| {
                parent.child(
                    div()
                        .look(waiting_look())
                        .child(account.waiting.to_string())
                        .child(div().look(Look::new().sr_only()).child(" waiting")),
                )
            })
    }
}

pub struct UserMenu04 {
    key: Key,
}

component!(UserMenu04);
ndekoui_gpui::default_new!(UserMenu04);

#[allow(dead_code)]
impl UserMenu04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for UserMenu04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current = use_signal(window, cx, || ACCOUNTS[0].mail.to_string());
        let is_switching = use_signal(window, cx, || false);
        use_cleanup_effect(window, cx, {
            let is_switching = is_switching.clone();
            move || {
                if !is_switching() {
                    return;
                }
                let timer = start_timeout(
                    {
                        let is_switching = is_switching.clone();
                        move || is_switching.set(false)
                    },
                    SWITCH_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let account = account_of(&current());
        let choose = {
            let current = current.clone();
            let is_switching = is_switching.clone();
            move |mail: String| {
                current.set(mail);
                is_switching.set(true);
            }
        };
        FaceStage::new()
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(face_trigger_look())
                            .disabled(is_switching())
                            .child(
                                Face::new()
                                    .name(account.name)
                                    .hint(hint_of(account, is_switching())),
                            )
                            .map(|parent| {
                                if is_switching() {
                                    return parent.child(
                                        LoaderCircleIcon::new().look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .size_3p5()
                                                .flex_shrink_0()
                                                .animate(Animation::Spin),
                                        ),
                                    );
                                }
                                parent.child(ChevronsUpDownIcon::new().look(face_chevron_look()))
                            }),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().w_72())
                            .child(DropdownMenuLabel::new().child("Accounts on this computer"))
                            .child(
                                DropdownMenuRadioGroup::new()
                                    .value(current())
                                    .on_value_change(choose)
                                    .children(ACCOUNTS.iter().map(|option| {
                                        AccountOption::new()
                                            .key(option.mail)
                                            .account(option.mail)
                                            .is_current(option.mail == account.mail)
                                    })),
                            )
                            .child(DropdownMenuSeparator::new())
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(notice("The sign in screen would open here"))
                                    .child(PlusIcon::new())
                                    .child("Add an account"),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(notice("Every account would be signed out here"))
                                    .child(LogOutIcon::new())
                                    .child("Sign out of all accounts"),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(format!("Signed in as {}", account.name)))
    }
}
