use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{ArrowLeftRightIcon, BoxIcon, CheckIcon, ChevronsUpDownIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};
use crate::components::ui::label::Label;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::ui::switch::Switch;

const WORK_MS: u64 = 1000;

const APP: &str = "Tidewater Reports";

const ACCOUNTS: [&str; 2] = ["mireille@fernhollow.example", "mireille@postbox.example"];

fn account_trigger_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn scope_row_look() -> Look {
    Look::new().flex().items_start().gap_3().px_3().py_3()
}

#[derive(Clone)]
struct Scope {
    title: &'static str,
    detail: &'static str,
    is_required: bool,
}

const SCOPES: [Scope; 4] = [
    Scope {
        title: "Read your name and email",
        detail: "To show who made a report",
        is_required: true,
    },
    Scope {
        title: "Read your projects",
        detail: "Titles, dates and the people in them",
        is_required: true,
    },
    Scope {
        title: "Read your files",
        detail: "Only in the projects above",
        is_required: false,
    },
    Scope {
        title: "Post comments as you",
        detail: "A small label shows they come from the app",
        is_required: false,
    },
];

const FIRST_CHOICES: [bool; 4] = [true, true, true, false];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Consent,
    Allowed,
    Refused,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Consent => "consent",
        Step::Allowed => "allowed",
        Step::Refused => "refused",
    }
}

fn granted_line_of(choices: [bool; 4]) -> String {
    let count = choices.iter().filter(|is_on| **is_on).count();
    format!(
        "{APP} has {count} of the {} permissions it asked for.",
        SCOPES.len()
    )
}

struct ScopeRow {
    key: Key,
    index: usize,
    is_on: bool,
    on_change: EventHandler<(usize, bool)>,
}

component!(ScopeRow);

impl ScopeRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            is_on: false,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn is_on(mut self, is_on: bool) -> Self {
        self.is_on = is_on;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn((usize, bool)) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for ScopeRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            index,
            is_on,
            on_change,
            ..
        } = self;

        let switch_id = use_id(window, cx);
        let scope = &SCOPES[index];
        div()
            .look(scope_row_look())
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .map(|parent| {
                        if scope.is_required {
                            return parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(scope.title),
                            );
                        }
                        parent.child(
                            Label::new()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .r#for(switch_id.clone())
                                .child(scope.title),
                        )
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(scope.detail),
                    ),
            )
            .map(|parent| {
                if scope.is_required {
                    return parent.child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .flex_shrink_0()
                                    .items_center()
                                    .gap_1()
                                    .pt_0p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(CheckIcon::new().look(Look::new().size_3p5()))
                            .child("Needed"),
                    );
                }
                parent.child(
                    Switch::new()
                        .id(switch_id.clone())
                        .checked(is_on)
                        .on_checked_change(move |next: bool| on_change.call((index, next))),
                )
            })
    }
}

struct AccountMenu {
    key: Key,
    account: String,
    on_change: EventHandler<String>,
}

component!(AccountMenu);

impl AccountMenu {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            account: String::new(),
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn account(mut self, account: impl Into<String>) -> Self {
        self.account = account.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for AccountMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            account, on_change, ..
        } = self;

        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(cn([account_trigger_look(), focus_ring()]))
                    .child(
                        Avatar::new()
                            .look(Look::new().size_7())
                            .seed(account.clone()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Sharing from"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(account.clone()),
                            ),
                    )
                    .child(
                        ChevronsUpDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    ),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().using(|look, vars| look.w(vars.px("anchor-width"))))
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(account.clone())
                            .on_value_change(move |next: String| on_change.call(next))
                            .children(ACCOUNTS.into_iter().map(|option| {
                                DropdownMenuRadioItem::new()
                                    .key(option)
                                    .value(option)
                                    .close_on_click(true)
                                    .child(div().look(Look::new().truncate()).child(option))
                            })),
                    ),
            )
    }
}

pub struct AuthKit18 {
    key: Key,
}

component!(AuthKit18);
ndekoui_gpui::default_new!(AuthKit18);

#[allow(dead_code)]
impl AuthKit18 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit18 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Consent);
        let is_working = use_signal(window, cx, || false);
        let account = use_signal(window, cx, || ACCOUNTS[0].to_string());
        let choices = use_signal(window, cx, || FIRST_CHOICES);
        let finish = {
            let is_working = is_working.clone();
            let step = step.clone();
            move || {
                is_working.set(false);
                step.set(Step::Allowed);
            }
        };
        use_after(
            window,
            cx,
            {
                let is_working = is_working.clone();
                move || *is_working.read()
            },
            WORK_MS,
            finish,
        );

        let change_scope = {
            let choices = choices.clone();
            move |(index, is_on): (usize, bool)| {
                choices.write()[index] = is_on;
            }
        };
        let allow = {
            let is_working = is_working.clone();
            move |_: FormEvent| {
                prevent_default();
                is_working.set(true);
            }
        };
        let refuse = {
            let step = step.clone();
            move |_: ()| step.set(Step::Refused)
        };
        let start_over = {
            let choices = choices.clone();
            let step = step.clone();
            move |_: ()| {
                choices.set(FIRST_CHOICES);
                step.set(Step::Consent);
            }
        };

        let current = step();
        let shown_step = Drawing::new({
            let current = current.clone();
            move || {
                match current {
                Step::Consent => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .mark(
                                    div()
                                        .look(Look::new().flex().items_center().gap_3())
                                        .data("aria-hidden", true)
                                        .child(
                                            CompanyMark::new().seed(APP).size(CompanyMarkSize::Lg),
                                        )
                                        .child(
                                            ArrowLeftRightIcon::new()
                                                .look(
                                                    Look::new().text_color(theme().muted_foreground).size_4(),
                                                ),
                                        )
                                        .child(AuthMark::new().child(BoxIcon::new()))
                                        .into_any_element(),
                                )
                                .title(format!("{APP} wants to use your Halden account"))
                                .child("Made by Tidewater, outside Halden."),
                        )
                        .child(
                            AccountMenu::new()
                                .account(account())
                                .on_change({
                                    let account = account.clone();
                                    move |next: String| account.set(next)
                                }),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .ring(theme().hairline, theme().border)
                                        .children_look(|look| {
                                            look
                                                .not_last(|look| {
                                                    look.border_b(px(1.0)).border_color(theme().border)
                                                })
                                        })
                                        .rounded(theme().radius_lg),
                                )
                                .role(Role::List)
                                .aria_label("Permissions")
                                .children(
                                    choices()
                                        .into_iter()
                                        .enumerate()
                                        .map(|(index, is_on)| {
                                            ScopeRow::new()
                                                .key(index)
                                                .index(index)
                                                .is_on(is_on)
                                                .on_change(change_scope.clone())
                                        }),
                                ),
                        )
                        .child(
                            control::form(
                                allow.clone(),
                                div()
                                    .look(Look::new().flex().flex_col().gap_2())
                                    .child(
                                        SubmitButton::new()
                                            .label("Allow access")
                                            .working_label("Connecting")
                                            .is_working(is_working()),
                                    )
                                    .child(
                                        StepAction::new()
                                            .is_quiet(true)
                                            .disabled(is_working())
                                            .on_action(refuse.clone())
                                            .child("Refuse"),
                                    ),
                            ),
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
                                .child(
                                    "It never sees your password. You can take access back in Settings, Connected apps.",
                                ),
                        )
                        .into_any_element()
                }
                Step::Allowed => {
                    DoneStep::new()
                        .title("Access allowed")
                        .action("Take the access back")
                        .on_action(start_over.clone())
                        .child(granted_line_of(choices()))
                        .into_any_element()
                }
                Step::Refused => {
                    Roots::new()
                        .child(
                            div()
                                .look(Look::new())
                                .role(Role::Status)
                                .child(
                                    AuthHead::new()
                                        .mark(
                                            StatusOrb::new()
                                                .tone(StatusOrbTone::Neutral)
                                                .into_any_element(),
                                        )
                                        .title("Nothing was shared")
                                        .child(format!("{APP} was told that you refused.")),
                                ),
                        )
                        .child(
                            StepAction::new()
                                .on_action(start_over.clone())
                                .child("Look at the request again"),
                        )
                        .into_any_element()
                }
            }
            }
        });

        AuthCard::new().child(
            StepSwap::new()
                .step_key(key_of(current))
                .content(move || shown_step.clone()),
        )
    }
}
