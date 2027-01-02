use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{BellIcon, CreditCardIcon, Icon, LogOutIcon, UserIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{html, page, toast};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};

struct Row {
    label: &'static str,
    icon: Icon,
    done: &'static str,
}

static ROWS: [Row; 4] = [
    Row {
        label: "Profile",
        icon: UserIcon,
        done: "Your profile would open here",
    },
    Row {
        label: "Notifications",
        icon: BellIcon,
        done: "Your notifications would open here",
    },
    Row {
        label: "Billing",
        icon: CreditCardIcon,
        done: "Billing would open here",
    },
    Row {
        label: "Sign out",
        icon: LogOutIcon,
        done: "You would be signed out here",
    },
];

fn phone_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .h(rems(30.0))
        .w_full()
        .min_w_0()
        .max_w_80()
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_2xl)
}

fn avatar_button_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .rounded_full()
        .transition(Moves::SHADOW | Moves::MOVE, 150, Curve::OutStrong)
        .after(|look| look.absolute().inset_neg_1p5())
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

fn sheet_row_look() -> Look {
    Look::new()
        .flex()
        .h_11()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(theme().radius_md)
        .px_3()
        .text_left()
        .text_sm()
        .line_height(rems(1.25))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.bg(theme().foreground.opacity(0.05)))
        .svg_look(|look| look.text_color(theme().muted_foreground).size(rems(1.125)))
}

fn parcel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .rounded(theme().radius_xl)
        .px_3p5()
        .py_3()
}

const PARCELS: [(&str, &str); 3] = [
    ("Harbor Freight Co", "Out for delivery"),
    ("Pine and Oak", "Delivered at 9:12"),
    ("Kestrel Studio", "Waiting for pickup"),
];

const SHEET_NAME: &str = "user-menu-11";

const CLOSER: &str = "[data-sheet-close=\"user-menu-11\"]";

const OPENER: &str = "[data-user-opener]";

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

pub struct UserMenu11 {
    key: Key,
}

component!(UserMenu11);
ndekoui_gpui::default_new!(UserMenu11);

#[allow(dead_code)]
impl UserMenu11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for UserMenu11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let open = {
            let is_open = is_open.clone();
            move |_: ClickEvent| {
                is_open.set(true);
                focus_later(CLOSER);
            }
        };
        let close = use_callback(window, cx, {
            let is_open = is_open.clone();
            move |()| {
                is_open.set(false);
                focus_later(OPENER);
            }
        });
        html::tag()
            .look(phone_look())
            .child(
                html::tag()
                    .look(Look::new().flex().flex_1().flex_col().gap_3().p_4())
                    .inert(is_open())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child("Parcels"),
                            )
                            .child(
                                html::button()
                                    .look(avatar_button_look())
                                    .data("user-opener", true)
                                    .aria_label("Account of Ilan Brook")
                                    .aria_haspopup("dialog")
                                    .aria_expanded(is_open())
                                    .on_click(open)
                                    .child(
                                        Avatar::new().look(Look::new().size_8()).seed("Ilan Brook"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .role(Role::List)
                            .children(PARCELS.into_iter().map(|(name, state)| {
                                div()
                                    .id(name)
                                    .look(parcel_look())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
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
                                                    .flex_shrink_0()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(state),
                                    )
                            })),
                    ),
            )
            .child(
                InlineSheet::new()
                    .side(InlineSheetSide::Bottom)
                    .is_open(is_open())
                    .on_close({
                        let close = close.clone();
                        move |()| close.call(())
                    })
                    .label("Your account")
                    .close_label("Close your account")
                    .closer(InlineSheetCloser::Grip)
                    .name(SHEET_NAME)
                    .panel_look(Look::new().px_2().pb_2())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_3().px_3().pb_3())
                            .child(Avatar::new().look(Look::new().size_10()).seed("Ilan Brook"))
                            .child(
                                div()
                                    .look(Look::new().min_w_0())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Ilan Brook"),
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
                                            .child("ilan@halden.example"),
                                    ),
                            ),
                    )
                    .children(ROWS.iter().map(|row| {
                        html::button()
                            .key(row.label)
                            .look(sheet_row_look())
                            .on_click({
                                let close = close.clone();
                                let row = row;
                                move |_| {
                                    toast::message(row.done, ToastOptions::new());
                                    close.call(());
                                }
                            })
                            .child((row.icon).draw().into_any_element())
                            .child(row.label)
                    })),
            )
    }
}
