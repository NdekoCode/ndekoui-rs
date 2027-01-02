pub mod code_field;
pub mod code_sheet;
pub mod data;
pub mod parts;
pub mod setup_dialog;

use gpui::{Empty, Role};
use ndekoui_gpui::icons::{FireIcon, KeyIcon, LockIcon, MailIcon, ShieldCheckIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::switch::Switch;

use self::data::{PERSON, PERSON_EMAIL, PRODUCT_NAME, RECOVERY_CODES, Stage};
use self::parts::BrandLine;
use self::setup_dialog::SetupDialog;

fn state_badge_of(is_on: bool) -> BadgeVariant {
    if is_on {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn state_label_of(is_on: bool) -> &'static str {
    if is_on {
        return "On";
    }
    "Off"
}

fn state_line_of(is_on: bool) -> &'static str {
    if is_on {
        return "We ask for a code from your app each time you sign in somewhere new.";
    }
    "Only your password protects this account. Add a code from your phone."
}

struct SecurityRow {
    key: Key,
    icon: AnyElement,
    title: &'static str,
    line: String,
    badge: Option<AnyElement>,
    children: Vec<AnyElement>,
}

component!(SecurityRow);

impl SecurityRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            icon: Empty.into_any_element(),
            title: "",
            line: String::new(),
            badge: None,
            children: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = icon.into_any_element();
        self
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }

    pub fn badge(mut self, badge: impl IntoElement) -> Self {
        self.badge = Some(badge.into_any_element());
        self
    }
}

impl ParentElement for SecurityRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SecurityRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            icon,
            title,
            line,
            badge,
            children,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_4()
                    .gap_y_3()
                    .py_4(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_9()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .data("aria-hidden", true)
                    .child(icon),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().flex_basis(rems(14.0)))
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(title),
                            )
                            .children(badge),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(line),
                    ),
            )
            .children(children)
    }
}

pub struct Auth14 {
    key: Key,
}

component!(Auth14);
ndekoui_gpui::default_new!(Auth14);

#[allow(dead_code)]
impl Auth14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Auth14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_on = use_signal(window, cx, || false);
        let is_dialog_open = use_signal(window, cx, || false);
        let stage = use_signal(window, cx, || Stage::Scan);
        let is_turning_off = use_signal(window, cx, || false);
        let has_alerts = use_signal(window, cx, || true);

        let open_at = {
            let is_dialog_open = is_dialog_open.clone();
            let stage = stage.clone();
            move |next: Stage| {
                stage.set(next);
                is_dialog_open.set(true);
            }
        };

        let turn_off = {
            let is_on = is_on.clone();
            let is_turning_off = is_turning_off.clone();
            move |_| {
                is_on.set(false);
                is_turning_off.set(false);
                toast::message("Two-step sign-in is off", ToastOptions::new());
            }
        };

        let on = is_on();
        let code_count = RECOVERY_CODES.len();

        div()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .flex()
                    .min_h(vh(100.0))
                    .w_full()
                    .flex_col()
                    .gap_8()
                    .px_4()
                    .py_6()
                    .sm(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(42.0))
                            .items_center()
                            .justify_between()
                            .gap_4(),
                    )
                    .child(
                        BrandLine::new()
                            .name(PRODUCT_NAME)
                            .child(FireIcon::new().look(Look::new().size_4())),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_center().gap_2p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .text_right()
                                            .max_sm(|look| look.hidden()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(PERSON),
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
                                            .child(PERSON_EMAIL),
                                    ),
                            )
                            .child(Avatar::new().seed(PERSON)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(42.0))
                            .flex_col()
                            .gap_6(),
                    )
                    .role(Role::Main)
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .sm(|look| look.text_3xl().line_height(rems(2.25))),
                                    )
                                    .child("Sign-in and security"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child("How you prove it is you."),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .children_look(|look| {
                                        look
                                            .not_last(|look| {
                                                look.border_b(theme().hairline).border_color(theme().border)
                                            })
                                    })
                                    .rounded(theme().radius_xl)
                                    .px_5(),
                            )
                            .child(
                                SecurityRow::new()
                                    .icon(
                                        LockIcon::new()
                                            .look(Look::new().size_4())
                                            .into_any_element(),
                                    )
                                    .title("Password")
                                    .line("Last changed on 4 March"),
                            )
                            .child(
                                div()
                                    .child(
                                        SecurityRow::new()
                                            .icon(
                                                ShieldCheckIcon::new()
                                                    .look(Look::new().size_4())
                                                    .into_any_element(),
                                            )
                                            .title("Two-step sign-in")
                                            .line(state_line_of(on))
                                            .badge(
                                                Swap::new()
                                                    .swap_key(on.to_string())
                                                    .content({
                                                        let on = on.clone();
                                                        move || {
                                                            Badge::new()
                                                                .variant(state_badge_of(on))
                                                                .child(state_label_of(on))
                                                        }
                                                    })
                                                    .into_any_element(),
                                            )
                                            .map(|parent| {
                                                if on {
                                                    return parent
                                                        .child(
                                                            Button::new()
                                                                .variant(ButtonVariant::Outline)
                                                                .on_click(move |_| is_turning_off.set(true))
                                                                .child("Turn off"),
                                                        );
                                                }
                                                parent
                                                    .child(
                                                        Button::new()
                                                            .on_click({
                                                                let open_at = open_at.clone();
                                                                move |_| open_at(Stage::Scan)
                                                            })
                                                            .child("Set up"),
                                                    )
                                            }),
                                    )
                                    .child(
                                        Fold::new()
                                            .open(on)
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .bg(theme().foreground.opacity(0.035))
                                                            .mb_4()
                                                            .flex()
                                                            .flex_wrap()
                                                            .items_center()
                                                            .gap_3()
                                                            .rounded(theme().radius_lg)
                                                            .p_3(),
                                                    )
                                                    .child(
                                                        KeyIcon::new()
                                                            .look(
                                                                Look::new().text_color(theme().muted_foreground).size_4(),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex_1().text_size(px(13.0)))
                                                            .child(format!("{code_count} recovery codes left")),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .variant(ButtonVariant::Outline)
                                                            .on_click(move |_| open_at(Stage::Codes))
                                                            .child("Show codes"),
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                SecurityRow::new()
                                    .icon(
                                        MailIcon::new()
                                            .look(Look::new().size_4())
                                            .into_any_element(),
                                    )
                                    .title("Sign-in emails")
                                    .line("We write to you when a new device signs in.")
                                    .child(
                                        Switch::new()
                                            .aria_label("Sign-in emails")
                                            .checked(has_alerts())
                                            .on_checked_change(move |next: bool| has_alerts.set(next)),
                                    ),
                            ),
                    ),
            )
            .child(
                SetupDialog::new(is_dialog_open, stage)
                    .on_confirmed(move |_| is_on.set(true)),
            )
            .child(
                AlertDialog::new()
                    .open(is_turning_off())
                    .on_open_change(move |next: bool| is_turning_off.set(next))
                    .child(
                        AlertDialogContent::new()
                            .child(
                                AlertDialogHeader::new()
                                    .child(
                                        AlertDialogTitle::new().child("Turn off two-step sign-in?"),
                                    )
                                    .child(
                                        AlertDialogDescription::new()
                                            .child(
                                                "Your password alone will open this account, and your recovery codes stop working.",
                                            ),
                                    ),
                            )
                            .child(
                                AlertDialogFooter::new()
                                    .child(AlertDialogCancel::new().child("Keep it on"))
                                    .child(
                                        AlertDialogAction::new()
                                            .variant(ButtonVariant::Destructive)
                                            .on_click(turn_off)
                                            .child("Turn off"),
                                    ),
                            ),
                    ),
            )
    }
}
