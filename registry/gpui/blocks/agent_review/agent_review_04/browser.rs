use gpui::{Pixels, Point, Role, point};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, LockIcon, MousePointerIcon};
use ndekoui_gpui::number_format::NumberLocale;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::data::{
    ADDON_PRICE, DOMAINS, OPERATOR, PRICE_FORMAT, PageId, PointerTarget, SITE_NAME, format_price,
    total_of,
};
use super::session::Frame;

const VIEWPORT: &str = "controlled-browser";

const REACH_X: f32 = 0.6;

const REACH_Y: f32 = 0.55;

fn target_name_of(target: PointerTarget) -> String {
    format!("browser-target={}", target.key())
}

fn name_target(target: PointerTarget) -> impl IntoElement {
    page::name_place(target_name_of(target))
}

/// Where the drawn pointer stands. It keeps its last spot, unseen, while it has no target.
struct PointerPlace {
    spot: Point<Pixels>,
    is_shown: bool,
}

impl PointerPlace {
    fn look(&self) -> Look {
        let look = Look::new().translate(self.spot.x, self.spot.y);
        if self.is_shown {
            return look;
        }
        look.opacity(0.0)
    }
}

#[track_caller]
fn use_pointer_place(
    window: &mut Window,
    cx: &mut App,
    target: Option<PointerTarget>,
) -> PointerPlace {
    let name = target.map(target_name_of).unwrap_or_default();
    let place = page::use_place_in(window, cx, &name, VIEWPORT);
    let last = use_hook(window, cx, || CopyValue::new(Point::<Pixels>::default()));
    if let Some(place) = place {
        let x = place.left() + place.size.width * REACH_X;
        let y = place.top() + place.size.height * REACH_Y;
        last.set(point(x, y));
    }
    let spot = *last.peek();
    PointerPlace {
        spot,
        is_shown: place.is_some(),
    }
}

fn drawn_button_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .flex()
        .h_7()
        .items_center()
        .rounded_full()
        .px_3()
        .font_weight(FontWeight::MEDIUM)
}

fn period_look() -> Look {
    Look::new()
        .h_6()
        .rounded(theme().radius_md)
        .px_2p5()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .enabled(|look| look.cursor_pointer())
}

fn addon_look() -> Look {
    Look::new()
        .mx_neg_1p5()
        .flex()
        .h_8()
        .w_fit()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_1p5()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .enabled(|look| {
            look.cursor_pointer()
                .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        })
}

fn addon_box_look() -> Look {
    Look::new()
        .flex()
        .size_4()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn pointer_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_0()
        .left_0()
        .flex()
        .items_start()
        .transition(Moves::MOVE | Moves::OPACITY, 500, Curve::InOutStrong)
        .motion_reduce(|look| look.no_transition())
}

#[derive(Clone, PartialEq)]
pub struct FormHandlers {
    pub can_act: bool,
    pub is_addon_pressed: bool,
    pub on_toggle_addon: EventHandler<()>,
    pub on_period_change: EventHandler<u8>,
}

#[derive(Clone)]
struct PeriodOption {
    period: u8,
    label: &'static str,
}

static PERIODS: [PeriodOption; 2] = [
    PeriodOption {
        period: 1,
        label: "1 year",
    },
    PeriodOption {
        period: 2,
        label: "2 years",
    },
];

fn target_of_domain(is_due: bool) -> Option<PointerTarget> {
    if is_due {
        return Some(PointerTarget::Row);
    }
    None
}

struct ListPage {
    key: Key,
}

component!(ListPage);

impl ListPage {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ListPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child("Domains"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(DOMAINS.iter().map(|domain| {
                        div()
                            .id(domain.name)
                            .look(
                                Look::new()
                                    .flex()
                                    .h_9()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .rounded(theme().radius_md)
                                    .px_2()
                                    .odd(|look| look.bg(theme().foreground.opacity(0.03))),
                            )
                            .when_some(target_of_domain(domain.is_due), |parent, target| {
                                parent.child(name_target(target))
                            })
                            .child(
                                div()
                                    .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                                    .child(domain.name),
                            )
                            .when(domain.is_due, |parent| {
                                parent.child(
                                    Badge::new()
                                        .variant(BadgeVariant::Warning)
                                        .child(domain.note),
                                )
                            })
                            .when(!domain.is_due, |parent| {
                                parent.child(
                                    div()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .child(domain.note),
                                )
                            })
                    })),
            )
    }
}

struct DomainPage {
    key: Key,
}

component!(DomainPage);

impl DomainPage {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DomainPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().items_start().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child("tallis.example"),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child("Registered until 12 November 2026. Renewal is not automatic."),
            )
            .child(
                div()
                    .look(drawn_button_look())
                    .child(name_target(PointerTarget::Renew))
                    .child("Renew"),
            )
    }
}

fn period_tone_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new()
            .bg(theme().card)
            .ring(theme().hairline, theme().foreground.opacity(0.15))
            .shadow_css(&[
                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.06)).blur_radius(px(2.0))
            ])
            .dark(|look| look.bg(theme().foreground.opacity(0.1)));
    }
    Look::new().text_color(theme().muted_foreground)
}

fn box_tone_of(is_checked: bool) -> Look {
    if is_checked {
        return Look::new()
            .bg(theme().primary)
            .text_color(theme().primary_foreground);
    }
    Look::new().ring(theme().hairline, theme().foreground.opacity(0.3))
}

fn pressed_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new().scale(0.96).bg(theme().foreground.opacity(0.08));
    }
    Look::new()
}

struct PeriodButton {
    key: Key,
    period: u8,
    label: &'static str,
    is_selected: bool,
    can_act: bool,
    on_period_change: EventHandler<u8>,
}

component!(PeriodButton);

impl PeriodButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            period: 0,
            label: "",
            is_selected: false,
            can_act: false,
            on_period_change: Callback::new(|_| {}),
        }
    }

    pub fn period(mut self, period: u8) -> Self {
        self.period = period;
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn can_act(mut self, can_act: bool) -> Self {
        self.can_act = can_act;
        self
    }

    pub fn on_period_change(mut self, on_period_change: impl Fn(u8) + 'static) -> Self {
        self.on_period_change = Callback::new(on_period_change);
        self
    }
}

impl RenderOnce for PeriodButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            period,
            label,
            is_selected,
            can_act,
            on_period_change,
            ..
        } = self;

        let looks = cn([period_look(), period_tone_of(is_selected)]);

        html::button()
            .look(looks)
            .aria_pressed(is_selected)
            .disabled(!can_act)
            .on_click(move |_| on_period_change.call(period))
            .child(label)
    }
}

struct RenewPage {
    key: Key,
    frame: Frame,
    form: FormHandlers,
}

component!(RenewPage);

impl RenewPage {
    #[track_caller]
    pub fn new(frame: Frame, form: FormHandlers) -> Self {
        Self {
            key: Key::here(),
            frame,
            form,
        }
    }
}

impl RenderOnce for RenewPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { frame, form, .. } = self;

        let total = total_of(frame.period, frame.has_addon);
        let own_addon_look = cn([addon_look(), pressed_of(form.is_addon_pressed)]);
        let box_look = cn([addon_box_look(), box_tone_of(frame.has_addon)]);
        let addon_price = format_price(ADDON_PRICE);
        let has_addon = frame.has_addon;

        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child("Renew tallis.example"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.05))
                            .flex()
                            .w_fit()
                            .gap_0p5()
                            .rounded(theme().radius_lg)
                            .p_0p5(),
                    )
                    .role(Role::Group)
                    .aria_label("Period")
                    .child(name_target(PointerTarget::Period))
                    .children(PERIODS.iter().map(|option| {
                        PeriodButton::new()
                            .key(option.period.to_string())
                            .period(option.period)
                            .label(option.label)
                            .is_selected(frame.period == option.period)
                            .can_act(form.can_act)
                            .on_period_change({
                                let callback = form.on_period_change.clone();
                                move |event| callback.call(event)
                            })
                    })),
            )
            .child(
                html::button()
                    .look(own_addon_look)
                    .role(Role::CheckBox)
                    .aria_checked(has_addon)
                    .disabled(!form.can_act)
                    .on_click(move |_| form.on_toggle_addon.call(()))
                    .child(div().look(box_look).when(has_addon, |parent| {
                        parent.child(
                            CheckIcon::new()
                                .look(Look::new().size_3())
                                .stroke_width(2.5),
                        )
                    }))
                    .child(format!("Privacy protection, {addon_price} a year")),
            )
            .child(
                div()
                    .look(Look::new().flex().items_end().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Total, illustrative"),
                            )
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(relative(1.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(total)
                                    .locale(NumberLocale::EnIe)
                                    .format(PRICE_FORMAT),
                            ),
                    )
                    .child(
                        div()
                            .look(drawn_button_look())
                            .child(name_target(PointerTarget::Pay))
                            .child("Pay"),
                    ),
            )
    }
}

struct DonePage {
    key: Key,
}

component!(DonePage);

impl DonePage {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DonePage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .m_auto()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .text_center(),
            )
            .child(StatusOrb::new().tone(StatusOrbTone::Success))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child("Renewed until 12 November 2027"),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child("A receipt was sent to the account email."),
            )
    }
}

fn waiting_tone_of(is_waiting: bool) -> Look {
    if is_waiting {
        return Look::new().opacity(0.4);
    }
    Look::new().opacity(1.0)
}

fn pointer_word_of(is_waiting: bool) -> String {
    if is_waiting {
        return format!("{} waits", OPERATOR.name);
    }
    OPERATOR.name.to_string()
}

pub struct BrowserFrame {
    key: Key,
    frame: Frame,
    is_agent_waiting: bool,
    form: FormHandlers,
}

component!(BrowserFrame);

#[allow(dead_code)]
impl BrowserFrame {
    #[track_caller]
    pub fn new(frame: Frame, form: FormHandlers) -> Self {
        Self {
            key: Key::here(),
            frame,
            is_agent_waiting: false,
            form,
        }
    }

    /// What measures or watches the element for its caller.
    pub fn is_agent_waiting(mut self, is_agent_waiting: bool) -> Self {
        self.is_agent_waiting = is_agent_waiting;
        self
    }
}

impl RenderOnce for BrowserFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            frame,
            is_agent_waiting,
            form,
            ..
        } = self;

        let color = series_color_of(OPERATOR.series);
        let place = use_pointer_place(window, cx, frame.pointer);
        let own_pointer_look = cn([
            pointer_look(),
            waiting_tone_of(is_agent_waiting),
            place.look(),
        ]);
        let pointer_word = pointer_word_of(is_agent_waiting);
        let url = frame.page.url();

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .overflow_hidden()
                    .rounded(theme().radius_xl)
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .h_10()
                            .items_center()
                            .gap_2()
                            .px_3(),
                    )
                    .child(CompanyMark::new().seed(SITE_NAME))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .flex()
                                    .h_6()
                                    .min_w_0()
                                    .flex_1()
                                    .items_center()
                                    .gap_1p5()
                                    .rounded_full()
                                    .px_2p5()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .dark(|look| look.bg(theme().foreground.opacity(0.05))),
                            )
                            .child(
                                LockIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .size_3()
                                        .flex_shrink_0(),
                                ),
                            )
                            .child(div().look(Look::new().truncate()).child(url)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .min_h(rems(15.5))
                            .flex_col()
                            .overflow_hidden()
                            .p_4()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .aria_label(format!("Controlled browser, {SITE_NAME}"))
                    .child(page::name_place(VIEWPORT))
                    .when(frame.page == PageId::Blank, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().text_color(theme().muted_foreground).m_auto())
                                .child("Opening the browser"),
                        )
                    })
                    .when(frame.page == PageId::List, |parent| {
                        parent.child(ListPage::new())
                    })
                    .when(frame.page == PageId::Domain, |parent| {
                        parent.child(DomainPage::new())
                    })
                    .when(frame.page == PageId::Renew, |parent| {
                        parent.child(RenewPage::new(frame, form))
                    })
                    .when(frame.page == PageId::Done, |parent| {
                        parent.child(DonePage::new())
                    })
                    .child(
                        div()
                            .look(own_pointer_look)
                            .data("aria-hidden", true)
                            .child(
                                MousePointerIcon::new().look(cn([
                                    Look::new()
                                        .size_4()
                                        .using(|look, vars| look.fill(vars.current())),
                                    Look::new().text_color(color),
                                ])),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().var("gem", color),
                                        Look::new()
                                            .using(|look, vars| {
                                                look.gem_plate(vars.color_or("gem", vars.current()))
                                            })
                                            .mt_3()
                                            .rounded_full()
                                            .px_1p5()
                                            .py_0p5()
                                            .text_size(px(10.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .whitespace_nowrap(),
                                    ]))
                                    .child(pointer_word),
                            ),
                    ),
            )
    }
}
