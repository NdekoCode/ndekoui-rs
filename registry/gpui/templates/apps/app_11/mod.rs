pub mod data;
pub mod detail;
pub mod dom;
pub mod model;
pub mod picture;
pub mod picture_view;
pub mod prompt_bar;
pub mod settings_panel;
pub mod shelves;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::data::STUDIO_NAME;
use self::detail::Viewer;
use self::dom::keep_focus;
use self::model::{SHELVES, Shelf, Studio};
use self::prompt_bar::PromptBar;
use self::settings_panel::SettingsPanel;
use self::shelves::{Collection, Generations};

const BEAT_MS: u64 = 110;

fn shelf_segments() -> Vec<Segment> {
    let shelves = SHELVES.into_iter();
    let segments = shelves.map(|shelf| Segment::new(shelf.label(), shelf.label()));
    segments.collect()
}

fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

struct Stage {
    key: Key,
    studio: Signal<Studio>,
}

component!(Stage);

impl Stage {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for Stage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let shelf = studio.read().shelf;
        let is_detail_open = studio.read().open.is_some();
        if is_detail_open {
            return Viewer::new(studio).into_any_element();
        }
        match shelf {
            Shelf::Generations => Generations::new(studio).into_any_element(),
            Shelf::Collection => Collection::new(studio).into_any_element(),
        }
    }
}

#[derive(Clone, Copy)]
struct Place {
    picture: Option<u32>,
    is_settings_open: bool,
}

fn place_of(studio: &Studio) -> Place {
    Place {
        picture: studio.open,
        is_settings_open: studio.is_settings_open,
    }
}

fn landings_of(before: Place, now: Place) -> Vec<String> {
    let mut landings = Vec::new();
    if now.is_settings_open {
        landings.push("[data-sheet-close='settings']".to_string());
    }
    if before.is_settings_open {
        landings.push("button[aria-label='Settings']".to_string());
    }
    if now.picture.is_some() {
        landings.push("section[aria-label='Picture']".to_string());
    }
    if let Some(id) = before.picture {
        landings.push(format!("[data-picture='{id}']"));
    }
    landings
}

pub struct App11 {
    key: Key,
}

component!(App11);
ndekoui_gpui::default_new!(App11);

#[allow(dead_code)]
impl App11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let studio = use_signal(window, cx, Studio::new);
        let is_running = use_memo(window, cx, {
            let studio = studio.clone();
            move || studio.read().is_running()
        });
        let shelf = studio.read().shelf;
        let is_settings_open = studio.read().is_settings_open;
        let is_detail_open = studio.read().open.is_some();
        let message = studio.read().spoken.clone();

        use_cleanup_effect(window, cx, {
            let studio = studio.clone();
            move || {
                if !is_running() {
                    return;
                }
                let timer = start_interval(
                    {
                        let studio = studio.clone();
                        move || studio.write().beat()
                    },
                    BEAT_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });

        let last = use_signal(window, cx, || place_of(&studio.peek()));
        let keep = {
            let studio = studio.clone();
            move || {
                let now = place_of(&studio.peek());
                let before = std::mem::replace(&mut *last.write(), now);
                keep_focus(landings_of(before, now));
            }
        };
        let handle_keys = {
            let keep = keep.clone();
            let studio = studio.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                if is_escape {
                    studio.write().close();
                    keep();
                }
            }
        };

        html::tag()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .h(vh(100.0))
                    .min_h(rems(40.0))
                    .w_full()
                    .overflow_hidden(),
            )
            .tabindex(-1)
            .on_click(move |_| keep())
            .on_key_down(handle_keys)
            .child(
                div()
                    .look(Look::new().relative().flex().h_full().overflow_hidden())
                    .child(
                        html::tag()
                            .look(Look::new().flex().min_w_0().flex_1())
                            .inert(inert_of(is_settings_open).is_some())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().sidebar)
                                            .hidden()
                                            .w_64()
                                            .flex_shrink_0()
                                            .overflow_y_scroll()
                                            .at_container(px(896.0), |look| look.block()),
                                    )
                                    .role(Role::Complementary)
                                    .aria_label("Settings")
                                    .child(SettingsPanel::new(studio)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().relative().flex().min_w_0().flex_1().flex_col(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .h(rems(3.5))
                                                    .flex_shrink_0()
                                                    .items_center()
                                                    .gap_3()
                                                    .px_4(),
                                            )
                                            .child(
                                                CompanyMark::new()
                                                    .look(
                                                        Look::new()
                                                            .size_6()
                                                            .rounded(theme().radius_md),
                                                    )
                                                    .seed(STUDIO_NAME),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::SEMIBOLD),
                                                    )
                                                    .child(STUDIO_NAME),
                                            )
                                            .child(
                                                Badge::new()
                                                    .look(
                                                        Look::new()
                                                            .hidden()
                                                            .at_container(px(576.0), |look| {
                                                                look.flex()
                                                            }),
                                                    )
                                                    .variant(BadgeVariant::Secondary)
                                                    .child("Generated patterns"),
                                            )
                                            .child(
                                                Segments::new()
                                                    .look(Look::new().ml_auto())
                                                    .label("Shelf")
                                                    .value(shelf.label())
                                                    .segments(shelf_segments())
                                                    .on_value_change({
                                                        let studio = studio.clone();
                                                        move |label: String| {
                                                            studio.write().show_shelf(&label)
                                                        }
                                                    }),
                                            ),
                                    )
                                    .child(
                                        html::tag()
                                            .look(
                                                Look::new()
                                                    .container()
                                                    .min_h_0()
                                                    .flex_1()
                                                    .overflow_y_scroll()
                                                    .px_4()
                                                    .pt_2()
                                                    .pb_48(),
                                            )
                                            .role(Role::Main)
                                            .tabindex(-1)
                                            .child(Stage::new(studio)),
                                    )
                                    .when(!is_detail_open, |parent| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .pointer_events_none()
                                                        .absolute()
                                                        .left_0()
                                                        .right_0()
                                                        .bottom_0()
                                                        .px_4()
                                                        .pb_4(),
                                                )
                                                .child(PromptBar::new(studio)),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        InlineSheet::new()
                            .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                            .name("settings")
                            .label("Settings")
                            .close_label("Close the settings")
                            .side(InlineSheetSide::Bottom)
                            .is_open(is_settings_open)
                            .panel_look(Look::new().max_h_calc(1.0, px(-16.0)).overflow_y_scroll())
                            .on_close({
                                let studio = studio.clone();
                                move |()| studio.write().is_settings_open = false
                            })
                            .child(SettingsPanel::new(studio)),
                    )
                    .child(LiveRegion::new().message(message)),
            )
    }
}
