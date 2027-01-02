pub mod check_ins;
pub mod data;
pub mod entry_card;
pub mod glyphs;
pub mod goals;
pub mod model;
pub mod trends;
pub mod view_bar;
pub mod week_strip;

use gpui::KeyDownEvent;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::check_ins::CheckIns;
use self::entry_card::EntryCard;
use self::goals::Goals;
use self::model::{Journal, VIEWS, View};
use self::trends::Trends;
use self::view_bar::ViewBar;
use self::week_strip::WeekStrip;

fn view_segments() -> Vec<Segment> {
    let labels = VIEWS.into_iter().map(View::label);
    labels.map(|label| Segment::new(label, label)).collect()
}

fn view_named(label: &str) -> View {
    let mut views = VIEWS.into_iter();
    let found = views.find(|view| view.label() == label);
    found.unwrap_or(View::Today)
}

fn act_on_key(event: &KeyDownEvent, journal: Signal<Journal>) {
    let modifiers = event.keystroke.modifiers;
    let is_command = modifiers.control || modifiers.platform;
    if is_command {
        return;
    }
    journal.write().press_key(&html::key_of(&event).to_string());
}

pub struct App20 {
    key: Key,
}

component!(App20);
ndekoui_gpui::default_new!(App20);

#[allow(dead_code)]
impl App20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App20 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let journal = use_signal(window, cx, Journal::new);
        let view = journal.read().view;
        let title = journal.read().day_title();
        let message = journal.read().spoken.clone();
        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .container()
                    .flex()
                    .h(vh(100.0))
                    .min_h(rems(40.0))
                    .w_full()
                    .flex_col()
                    .overflow_hidden(),
            )
            .tabindex(-1)
            .on_key_down({
                let journal = journal.clone();
                move |event: KeyDownEvent| act_on_key(&event, journal)
            })
            .child(
                div()
                    .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(64.0))
                                    .flex_col()
                                    .gap_4()
                                    .px_3()
                                    .py_4()
                                    .at_container(px(768.0), |look| look.gap_6().px_6().py_6()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_4()
                                            .px_1(),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .text_xl()
                                                            .line_height(rems(1.75))
                                                            .font_weight(FontWeight::SEMIBOLD),
                                                    )
                                                    .child(title),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child("Daily journal, illustrative entries"),
                                            ),
                                    )
                                    .child(
                                        Segments::new()
                                            .look(
                                                Look::new()
                                                    .hidden()
                                                    .at_container(px(768.0), |look| look.flex()),
                                            )
                                            .label("View")
                                            .value(view.label())
                                            .segments(view_segments())
                                            .on_value_change({
                                                let journal = journal.clone();
                                                move |label: String| {
                                                    journal.write().view = view_named(&label);
                                                }
                                            }),
                                    ),
                            )
                            .child(match view {
                                View::Today => Roots::new()
                                    .child(WeekStrip::new(journal))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .grid()
                                                    .items_start()
                                                    .gap_3()
                                                    .at_container(px(896.0), |look| {
                                                        look.grid_columns(&[
                                                            Track::Fr(3.0),
                                                            Track::Fr(2.0),
                                                        ])
                                                    }),
                                            )
                                            .child(CheckIns::new(journal))
                                            .child(EntryCard::new(journal)),
                                    )
                                    .into_any_element(),
                                View::Trends => Trends::new(journal).into_any_element(),
                                View::Goals => Goals::new(journal).into_any_element(),
                            }),
                    ),
            )
            .child(ViewBar::new(journal))
            .child(LiveRegion::new().message(message))
    }
}
