use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    ChartBarIcon, CreditCardIcon, EllipsisIcon, Icon, InboxIcon, LogOutIcon, PackageIcon,
    SlidersIcon, UserIcon, UsersIcon,
};
use ndekoui_gpui::position::{Align, Side};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::user_menu::parts::face::{
    Face, face_chevron_look, face_trigger_look, notice,
};

struct Row {
    label: &'static str,
    icon: Icon,
}

static ROWS: [Row; 4] = [
    Row {
        label: "Inbox",
        icon: InboxIcon,
    },
    Row {
        label: "Orders",
        icon: PackageIcon,
    },
    Row {
        label: "Customers",
        icon: UsersIcon,
    },
    Row {
        label: "Reports",
        icon: ChartBarIcon,
    },
];

fn panel_look() -> Look {
    Look::new()
        .bg(theme().sidebar)
        .ring(theme().hairline, theme().border)
        .flex()
        .h_96()
        .w_full()
        .min_w_0()
        .max_w(rems(15.0))
        .flex_col()
        .rounded(theme().radius_xl)
        .p_2()
}

fn nav_row_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("aria-current=page", |look| {
            look.bg(theme().foreground.opacity(0.07))
        })
        .svg_look(|look| look.text_color(theme().muted_foreground).size_4())
}

fn aria_current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

const ROOM_REM: f64 = 43.0;

fn menu_side_of(is_narrow: bool) -> Side {
    if is_narrow {
        return Side::Top;
    }
    Side::Right
}

pub struct UserMenu06 {
    key: Key,
}

component!(UserMenu06);
ndekoui_gpui::default_new!(UserMenu06);

#[allow(dead_code)]
impl UserMenu06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for UserMenu06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current = use_signal(window, cx, || ROWS[1].label);
        let room = use_is_narrow(window, cx, ROOM_REM);
        let side = menu_side_of(room.is_narrow());
        div()
            .look(Look::new().flex().w_full().justify_center())
            .child(
                div()
                    .look(panel_look())
                    .child(
                        div()
                            .look(Look::new().flex().flex_1().flex_col().gap_px())
                            .role(Role::Navigation)
                            .aria_label("Halden")
                            .children(ROWS.iter().map(|row| {
                                html::button()
                                    .key(row.label)
                                    .look(nav_row_look())
                                    .when_some(
                                        aria_current_of(current() == row.label),
                                        |parent, text| parent.aria_current(text),
                                    )
                                    .on_click({
                                        let current = current.clone();
                                        let row = row;
                                        move |_| current.set(row.label)
                                    })
                                    .child((row.icon).draw().into_any_element())
                                    .child(row.label)
                            })),
                    )
                    .child(
                        DropdownMenu::new()
                            .child(
                                DropdownMenuTrigger::new()
                                    .look(face_trigger_look())
                                    .child(
                                        Face::new().name("Ilan Brook").hint("ilan@halden.example"),
                                    )
                                    .child(EllipsisIcon::new().look(face_chevron_look())),
                            )
                            .child(
                                DropdownMenuContent::new()
                                    .look(Look::new().w(rems(13.0)))
                                    .side(side)
                                    .align(Align::End)
                                    .side_offset(14.0)
                                    .child(
                                        DropdownMenuItem::new()
                                            .on_click(notice("Your profile would open here"))
                                            .child(UserIcon::new())
                                            .child("Profile"),
                                    )
                                    .child(
                                        DropdownMenuItem::new()
                                            .on_click(notice("Billing would open here"))
                                            .child(CreditCardIcon::new())
                                            .child("Billing"),
                                    )
                                    .child(
                                        DropdownMenuItem::new()
                                            .on_click(notice("The preferences would open here"))
                                            .child(SlidersIcon::new())
                                            .child("Preferences"),
                                    )
                                    .child(DropdownMenuSeparator::new())
                                    .child(
                                        DropdownMenuItem::new()
                                            .on_click(notice("You would be signed out here"))
                                            .child(LogOutIcon::new())
                                            .child("Sign out"),
                                    ),
                            ),
                    ),
            )
            .child(room.probe())
    }
}
