use gpui::ClickEvent;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{ClockIcon, MapPinIcon, PencilIcon, TrashIcon, UsersIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::{ToastAction, ToastOptions};
use ndekoui_gpui::{html, toast};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::popover::{PopoverContent, PopoverDescription, PopoverTitle};

use super::data::CALENDARS;
use super::dates::long_date_of;
use super::dom::{focus_later, hold_typing};
use super::model::{Event, time_span_of};
use super::store::{Store, act};

fn fact_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_start()
        .gap_2()
        .text_size(px(13.0))
        .svg_look(|look| look.mt_0p5().size_3p5().flex_shrink_0())
}

pub fn delete_event(store: Store, id: u32) {
    let mut deleted = None;
    act(store, |agenda| deleted = agenda.delete(id));
    let Some(event) = deleted else {
        return;
    };
    let restore = move |_: &ClickEvent| act(store, |agenda| agenda.restore(event.clone()));
    let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
    toast::message("Event deleted", options);
}

pub struct EventDetails {
    key: Key,
    store: Store,
    event: Event,
}

component!(EventDetails);

#[allow(dead_code)]
impl EventDetails {
    #[track_caller]
    pub fn new(store: Store, event: Event) -> Self {
        Self {
            key: Key::here(),
            store,
            event,
        }
    }
}

impl RenderOnce for EventDetails {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, event, .. } = self;

        let id = event.id;
        let calendar = CALENDARS[event.calendar];
        let guests = event.guests.join(", ");
        PopoverContent::new().look(Look::new().w_72()).child(
            html::tag()
                .look(Look::new().flex().flex_col().gap_3())
                .on_key_down(move |event| hold_typing(&event))
                .on_pointer_down(move |_| stop_propagation())
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(div().look(cn([
                                    Look::new().size_2().rounded_full(),
                                    Look::new().bg(css_color(calendar.color)),
                                ])))
                                .child(calendar.name),
                        )
                        .child(
                            PopoverTitle::new()
                                .look(
                                    Look::new()
                                        .text_size(px(15.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .balance(),
                                )
                                .child(event.title.clone()),
                        )
                        .child(
                            PopoverDescription::new()
                                .look(Look::new().text_size(px(13.0)))
                                .child(long_date_of(event.day)),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(
                            div().look(fact_look()).child(ClockIcon::new()).child(
                                div()
                                    .look(Look::new().tabular())
                                    .child(time_span_of(&event)),
                            ),
                        )
                        .when(!event.place.is_empty(), |parent| {
                            parent.child(div().look(fact_look()).child(MapPinIcon::new()).child(
                                div().look(Look::new().min_w_0()).child(event.place.clone()),
                            ))
                        })
                        .when(!guests.is_empty(), |parent| {
                            parent.child(
                                div()
                                    .look(fact_look())
                                    .child(UsersIcon::new())
                                    .child(div().look(Look::new().min_w_0()).child(guests)),
                            )
                        }),
                )
                .child(
                    div()
                        .look(Look::new().flex().justify_end().gap_1p5())
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let id = id.clone();
                                    let store = store.clone();
                                    move |_| delete_event(store, id)
                                })
                                .child(TrashIcon::new())
                                .child("Delete"),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| {
                                    act(store, |agenda| agenda.edit(id));
                                    focus_later("[data-event-title]");
                                })
                                .child(PencilIcon::new())
                                .child("Edit event"),
                        ),
                ),
        )
    }
}
