use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;

use super::data::{APP_NAME, OWNER_NAME};
use super::model::{Ledger, PAGES};

fn tab_look() -> Look {
    Look::new()
        .relative()
        .h_9()
        .flex_shrink_0()
        .cursor_pointer()
        .rounded(theme().radius_md)
        .px_3()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn tab_look_of(is_active: bool) -> Look {
    if is_active {
        return Look::new()
            .bg(theme().foreground.opacity(0.07))
            .text_color(theme().foreground);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| look.text_color(theme().foreground))
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

pub struct TopBar {
    key: Key,
    ledger: Signal<Ledger>,
}

component!(TopBar);

#[allow(dead_code)]
impl TopBar {
    #[track_caller]
    pub fn new(ledger: Signal<Ledger>) -> Self {
        Self {
            key: Key::here(),
            ledger,
        }
    }
}

impl RenderOnce for TopBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { ledger, .. } = self;

        let ledger = ledger;
        let current = ledger.read().page;
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .hairline_b()
                    .border_color(theme().border)
                    .sticky()
                    .top_0()
                    .z(20),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(72.0))
                            .flex_wrap()
                            .items_center()
                            .gap_x_4()
                            .px_4()
                            .at_container(px(768.0), |look| look.h(rems(3.5)).flex_nowrap()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h(rems(3.5))
                                    .min_w_0()
                                    .flex_1()
                                    .items_center()
                                    .gap_2(),
                            )
                            .child(
                                CompanyMark::new()
                                    .look(Look::new().size_6().rounded(theme().radius_md))
                                    .seed(APP_NAME),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(APP_NAME),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .order(9999)
                                    .mx_neg_4()
                                    .flex()
                                    .w_calc(1.0, px(32.0))
                                    .gap_0p5()
                                    .overflow_x_scroll()
                                    .px_4()
                                    .pb_2()
                                    .at_container(px(768.0), |look| {
                                        look.order(0).mx_0().w_auto().p_0()
                                    }),
                            )
                            .role(Role::Navigation)
                            .aria_label("Pages")
                            .children(PAGES.into_iter().map(|page| {
                                html::button()
                                    .key(page.label())
                                    .look(cn([tab_look(), tab_look_of(page == current)]))
                                    .when_some(current_of(page == current), |parent, text| {
                                        parent.aria_current(text)
                                    })
                                    .on_click({
                                        let ledger = ledger.clone();
                                        let page = page.clone();
                                        move |_| ledger.write().go_to(page)
                                    })
                                    .child(page.label())
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_1()
                                    .items_center()
                                    .justify_end()
                                    .gap_3(),
                            )
                            .child(
                                Button::new()
                                    .aria_label("Add a transaction")
                                    .on_click(move |_| ledger.write().start_adding())
                                    .child(PlusIcon::new())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .hidden()
                                                    .at_container(px(512.0), |look| look.block()),
                                            )
                                            .child("Add"),
                                    ),
                            )
                            .child(Avatar::new().look(Look::new().size_8()).seed(OWNER_NAME)),
                    ),
            )
    }
}

pub struct MonthSwitcher {
    key: Key,
    ledger: Signal<Ledger>,
}

component!(MonthSwitcher);

#[allow(dead_code)]
impl MonthSwitcher {
    #[track_caller]
    pub fn new(ledger: Signal<Ledger>) -> Self {
        Self {
            key: Key::here(),
            ledger,
        }
    }
}

impl RenderOnce for MonthSwitcher {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { ledger, .. } = self;

        let ledger = ledger;
        let name = ledger.read().month().name;
        let has_earlier = ledger.read().has_earlier();
        let has_later = ledger.read().has_later();
        div()
            .look(Look::new().flex().items_center().gap_1())
            .role(Role::Group)
            .aria_label("Month")
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Earlier month")
                    .disabled(!has_earlier)
                    .on_click({
                        let ledger = ledger.clone();
                        move |_| ledger.write().show_earlier()
                    })
                    .child(ChevronLeftIcon::new()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_32()
                            .text_center()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child(name),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Later month")
                    .disabled(!has_later)
                    .on_click(move |_| ledger.write().show_later())
                    .child(ChevronRightIcon::new()),
            )
    }
}
