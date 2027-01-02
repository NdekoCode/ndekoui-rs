use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use super::model::{BatchRow, Shelf, Studio};
use super::picture_view::PictureTile;

fn pictures_look() -> Look {
    Look::new()
        .grid()
        .grid_cols(2)
        .items_start()
        .gap_2()
        .at_container(px(672.0), |look| look.grid_cols(4))
}

struct BatchSection {
    key: Key,
    row: BatchRow,
    on_open: EventHandler<u32>,
}

component!(BatchSection);

impl BatchSection {
    #[track_caller]
    pub fn new(row: BatchRow) -> Self {
        Self {
            key: Key::here(),
            row,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn on_open(mut self, on_open: impl Fn(u32) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for BatchSection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, on_open, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_2p5())
            .role(Role::Region)
            .aria_label(row.prompt.clone())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(row.prompt.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(row.line.clone()),
                    ),
            )
            .child(
                html::tag()
                    .look(pictures_look())
                    .aria_busy(row.is_running)
                    .children(row.pictures.into_iter().map(|picture| {
                        PictureTile::new(picture.clone())
                            .key(picture.id.to_string())
                            .on_open({
                                let on_open = on_open.clone();
                                move |event| on_open.call(event)
                            })
                    })),
            )
    }
}

pub struct Generations {
    key: Key,
    studio: Signal<Studio>,
}

component!(Generations);

#[allow(dead_code)]
impl Generations {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for Generations {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let rows = studio.read().batch_rows();
        let is_empty = rows.is_empty();
        div()
            .look(Look::new().flex().flex_col().gap_8())
            .when(is_empty, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .py_24()
                                .text_center()
                                .text_size(px(13.0)),
                        )
                        .child("Nothing drawn yet. Describe a picture below."),
                )
            })
            .children(rows.into_iter().map(|row| {
                BatchSection::new(row.clone())
                    .key(row.id.to_string())
                    .on_open({
                        let studio = studio.clone();
                        move |id: u32| studio.write().show(id)
                    })
            }))
    }
}

pub struct Collection {
    key: Key,
    studio: Signal<Studio>,
}

component!(Collection);

#[allow(dead_code)]
impl Collection {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for Collection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let pictures = studio.read().saved_pictures();
        if pictures.is_empty() {
            return div()
                .look(
                    Look::new()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_1()
                        .py_24()
                        .text_center(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_sm()
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child("The collection is empty"),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .max_w_72()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child("Open a picture and save it to find it here."),
                )
                .child(
                    Button::new()
                        .look(Look::new().mt_3())
                        .variant(ButtonVariant::Outline)
                        .on_click(move |_| studio.write().show_shelf(Shelf::Generations.label()))
                        .child("See generations"),
                )
                .into_any_element();
        }
        div()
            .look(pictures_look())
            .children(pictures.into_iter().map(|picture| {
                PictureTile::new(picture.clone())
                    .key(picture.id.to_string())
                    .on_open({
                        let studio = studio.clone();
                        move |id: u32| studio.write().show(id)
                    })
            }))
            .into_any_element()
    }
}
