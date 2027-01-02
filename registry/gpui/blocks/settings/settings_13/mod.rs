pub mod accounts;
pub mod dialogs;
pub mod model;

use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{PlugIcon, SearchIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::accounts::AccountRow;
use self::dialogs::{ConsentDialog, DisconnectDialog};
use self::model::{ALL, Hub, KINDS, Service};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const CONNECT_MS: u64 = 1_000;

fn kind_segments() -> Vec<Segment> {
    let kinds = KINDS.into_iter();
    let mut segments: Vec<Segment> = kinds
        .map(|kind| Segment::new(kind.label(), kind.label()))
        .collect();
    segments.insert(0, Segment::new(ALL, ALL));
    segments
}

struct OfferRow {
    key: Key,
    service: &'static Service,
    hub: Signal<Hub>,
}

component!(OfferRow);

impl OfferRow {
    #[track_caller]
    pub fn new(service: &'static Service, hub: Signal<Hub>) -> Self {
        Self {
            key: Key::here(),
            service,
            hub,
        }
    }
}

impl RenderOnce for OfferRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { service, hub, .. } = self;

        let hub = hub;
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .items_center()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .child(BrandTile::new().brand(service.brand))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(service.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(service.hint),
                    ),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .aria_label(format!("Connect {}", service.name))
                    .on_click(move |_| hub.write().ask(service.name))
                    .child("Connect"),
            )
    }
}

struct Offers {
    key: Key,
    hub: Signal<Hub>,
}

component!(Offers);

impl Offers {
    #[track_caller]
    pub fn new(hub: Signal<Hub>) -> Self {
        Self {
            key: Key::here(),
            hub,
        }
    }
}

impl RenderOnce for Offers {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { hub, .. } = self;

        let hub = hub;
        let offered = hub.read().offered();
        let query = hub.read().query.clone();
        let kind = hub.read().kind.clone();
        div()
            .look(cn([card_look(), Look::new().flex().flex_col().gap_4()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Add a service"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .at_container(px(576.0), |look| look.flex_row()),
                    )
                    .child(
                        div()
                            .look(Look::new().relative().min_w_0().flex_1())
                            .child(
                                SearchIcon::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .pointer_events_none()
                                            .absolute()
                                            .top_1_2()
                                            .left_2p5()
                                            .size_4()
                                            .translate_y(relative(-0.5)),
                                    ),
                            )
                            .child(
                                Input::new()
                                    .look(Look::new().pl_8())
                                    .r#type("search")
                                    .aria_label("Search a service")
                                    .placeholder("Search a service")
                                    .value(query)
                                    .on_value_change({
                                        let hub = hub.clone();
                                        move |text: String| hub.write().query = text
                                    }),
                            ),
                    )
                    .child(
                        Segments::new()
                            .label("Kind of service")
                            .value(kind)
                            .segments(kind_segments())
                            .on_value_change({
                                let hub = hub.clone();
                                move |label: String| hub.write().kind = label
                            }),
                    ),
            )
            .map(|parent| {
                if offered.is_empty() {
                    return parent
                        .child(
                            EmptyState::new()
                                .title("Nothing left to add here")
                                .description(
                                    "Every service that matches is connected, or the name is different.",
                                )
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .on_click(move |_| hub.write().clear())
                                        .child("Show every service"),
                                ),
                        );
                }
                parent
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .gap_2()
                                    .at_container(px(672.0), |look| look.grid_cols(2)),
                            )
                            .role(Role::List)
                            .children(
                                offered
                                    .into_iter()
                                    .map(|service| {
                                        OfferRow::new(service, hub).key(service.name)
                                    }),
                            ),
                    )
            })
    }
}

pub struct Settings13 {
    key: Key,
}

component!(Settings13);
ndekoui_gpui::default_new!(Settings13);

#[allow(dead_code)]
impl Settings13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Settings13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hub = use_signal(window, cx, Hub::new);
        let is_working = use_memo(window, cx, {
            let hub = hub.clone();
            move || hub.read().working.is_some()
        });
        use_cleanup_effect(window, cx, {
            let hub = hub.clone();
            move || {
                if !is_working() {
                    return;
                }
                let timer = start_timeout(
                    {
                        let hub = hub.clone();
                        move || hub.write().finish()
                    },
                    CONNECT_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let accounts = hub.read().accounts();
        let message = hub.read().spoken.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .min_h(vh(100.0))
                    .w_full()
                    .px_4()
                    .py_8(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(48.0))
                            .flex_col()
                            .gap_5(),
                    )
                    .child(
                        div()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_xl()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child("Integrations"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child("The services Loom talks to, and what each one may do."),
                            ),
                    )
                    .child(
                        div()
                            .look(card_look())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Connected accounts"),
                            )
                            .when(accounts.is_empty(), |parent| {
                                parent.child(
                                    EmptyState::new()
                                        .icon(PlugIcon::new().into_any_element())
                                        .title("Nothing is connected")
                                        .description("Pick a service below to start."),
                                )
                            })
                            .child(
                                div()
                                    .look(Look::new().mt_1().flex().flex_col())
                                    .role(Role::List)
                                    .children(accounts.into_iter().map(|account| {
                                        AccountRow::new(account.clone(), hub).key(account.name)
                                    })),
                            ),
                    )
                    .child(Offers::new(hub)),
            )
            .child(ConsentDialog::new(hub))
            .child(DisconnectDialog::new(hub))
            .child(LiveRegion::new().message(message))
    }
}
