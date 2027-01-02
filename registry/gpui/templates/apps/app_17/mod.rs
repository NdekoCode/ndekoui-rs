pub mod balance;
pub mod choice_menu;
pub mod data;
pub mod detail;
pub mod dialogs;
pub mod dispute_card;
pub mod dom;
pub mod lists;
pub mod model;
pub mod money;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::prelude::*;

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::balance::Balance;
use self::detail::{Detail, close_payment};
use self::dialogs::{AcceptDialog, PayoutDialog, RefundDialog};
use self::lists::{PaymentList, PayoutList};
use self::model::{Console, TABS, Tab};

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .absolute()
        .inset_0()
        .z(10)
        .transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
        .at_container(px(1024.0), |look| {
            look.ring(theme().hairline, theme().border)
                .relative()
                .z(0)
                .w(rems(22.0))
                .flex_shrink_0()
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
        })
        .starting(|look| look.translate_x(rems(1.0)).opacity(0.0))
}

fn panel_look_of(has_picked: bool) -> Look {
    if has_picked {
        return Look::new();
    }
    Look::new()
        .hidden()
        .at_container(px(1024.0), |look| look.block())
}

fn tab_segment_of(tab: Tab, open_disputes: usize) -> Segment {
    let label = tab.label();
    let has_count = tab == Tab::Disputes && open_disputes > 0;
    if has_count {
        return Segment::new(label, format!("{label} {open_disputes}"));
    }
    Segment::new(label, label)
}

fn act_on_key(event: &KeyDownEvent, desk: Signal<Console>) {
    let modifiers = event.keystroke.modifiers;
    let is_command = modifiers.control || modifiers.platform;
    if is_command {
        return;
    }
    let is_escape = html::key_of(&event) == WebKey::Escape;
    if is_escape {
        close_payment(desk);
        return;
    }
    desk.write().press_key(&html::key_of(&event).to_string());
}

pub struct App17 {
    key: Key,
}

component!(App17);
ndekoui_gpui::default_new!(App17);

#[allow(dead_code)]
impl App17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App17 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let desk = use_signal(window, cx, Console::new);
        let tab = desk.read().tab;
        let open_disputes = desk.read().open_disputes();
        let has_picked = desk.read().has_picked;
        let payment = desk.read().current();
        let message = desk.read().spoken.clone();
        let tabs = TABS.into_iter();
        let segments = tabs.map(|tab| tab_segment_of(tab, open_disputes));
        let segments = segments.collect::<Vec<_>>();
        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .container()
                    .relative()
                    .flex()
                    .h(vh(100.0))
                    .min_h(rems(40.0))
                    .w_full()
                    .flex_col()
                    .gap_3()
                    .overflow_hidden()
                    .p_3()
                    .at_container(px(768.0), |look| look.p_4()),
            )
            .tabindex(-1)
            .on_key_down({
                let desk = desk.clone();
                move |event: KeyDownEvent| act_on_key(&event, desk)
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_shrink_0()
                            .flex_wrap()
                            .items_center()
                            .gap_x_4()
                            .gap_y_2(),
                    )
                    .child(
                        CompanyMark::new()
                            .look(Look::new().size_7().rounded(theme().radius_md))
                            .seed("Alder Supply"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Alder Supply"),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().below_container(px(512.0), |look| look.w_full()))
                            .label("Section")
                            .value(tab.label())
                            .segments(segments)
                            .on_value_change({
                                let desk = desk.clone();
                                move |label: String| desk.write().open_tab(&label)
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .ml_auto()
                                    .hidden()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .at_container(px(896.0), |look| look.block()),
                            )
                            .child("J and K to move, R to refund"),
                    ),
            )
            .child(Balance::new(desk))
            .child(
                div()
                    .look(Look::new().flex().min_h_0().flex_1().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .flex()
                                    .min_h_0()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .rounded(theme().radius_xl)
                                    .p_2()
                                    .shadow_css(&[BoxShadow::new(
                                        px(0.0),
                                        px(1.0),
                                        black().opacity(0.04),
                                    )
                                    .blur_radius(px(2.0))]),
                            )
                            .role(Role::Main)
                            .map(|parent| {
                                if tab == Tab::Payouts {
                                    return parent.child(PayoutList::new(desk));
                                }
                                parent.child(PaymentList::new(desk))
                            }),
                    )
                    .when_some(payment, |parent, payment| {
                        parent.child(
                            div()
                                .look(cn([panel_look(), panel_look_of(has_picked)]))
                                .role(Role::Complementary)
                                .aria_label("Payment")
                                .child(Detail::new(payment, desk)),
                        )
                    }),
            )
            .child(RefundDialog::new(desk))
            .child(AcceptDialog::new(desk))
            .child(PayoutDialog::new(desk))
            .child(LiveRegion::new().message(message))
    }
}
