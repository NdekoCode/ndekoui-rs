use ndekoui_gpui::icons::BookmarkIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use super::model::Picture;
use super::picture::{Ratio, shapes_of};

fn tile_look() -> Look {
    Look::new()
        .group("group")
        .bg(theme().foreground.opacity(0.04))
        .relative()
        .block()
        .w_full()
        .cursor_pointer()
        .overflow_hidden()
        .rounded(theme().radius_lg)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .disabled(|look| look.cursor_default())
}

fn view_box_of(ratio: Ratio) -> String {
    let (width, height) = ratio.size();
    format!("0 0 {width} {height}")
}

fn label_of(picture: &Picture) -> String {
    if picture.progress < 100 {
        return format!("Drawing {}", picture.prompt);
    }
    format!("Open {}", picture.prompt)
}

pub struct Drawing {
    key: Key,
    picture: Picture,
    look: Option<Look>,
}

component!(Drawing);

#[allow(dead_code)]
impl Drawing {
    #[track_caller]
    pub fn new(picture: Picture) -> Self {
        Self {
            key: Key::here(),
            picture,
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for Drawing {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { picture, look, .. } = self;

        let shapes = shapes_of(picture.seed, &picture.recipe);
        let ready = shapes.len() * picture.progress as usize / 100;
        paint::vector_in(&view_box_of(picture.recipe.ratio))
            .look(look.unwrap_or_default())
            .data("aria-hidden", true)
            .shapes(
                shapes
                    .into_iter()
                    .take(ready)
                    .enumerate()
                    .map(|(_, shape)| {
                        paint::path(&shape.path).look(cn([
                            shape.fill.clone(),
                            Look::new()
                                .transition(Moves::OPACITY, 200, Curve::Default)
                                .motion_reduce(|look| look.no_transition())
                                .starting(|look| look.opacity(0.0)),
                        ]))
                    }),
            )
    }
}

pub struct PictureTile {
    key: Key,
    picture: Picture,
    on_open: EventHandler<u32>,
}

component!(PictureTile);

#[allow(dead_code)]
impl PictureTile {
    #[track_caller]
    pub fn new(picture: Picture) -> Self {
        Self {
            key: Key::here(),
            picture,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn on_open(mut self, on_open: impl Fn(u32) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for PictureTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            picture, on_open, ..
        } = self;

        let id = picture.id;
        let is_running = picture.progress < 100;
        let is_saved = picture.is_saved;
        let label = label_of(&picture);
        html::button()
            .look(tile_look())
            .aria_label(label)
            .data(format!("picture={id}"), true)
            .disabled(is_running)
            .on_click(move |_| on_open.call(id))
            .child(
                Drawing::new(picture).look(
                    Look::new()
                        .block()
                        .w_full()
                        .transition(Moves::MOVE, 200, Curve::OutStrong)
                        .group_active("group", |look| look.scale(0.98))
                        .motion_reduce(|look| look.no_transition()),
                ),
            )
            .when(is_saved, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().card)
                                .text_color(theme().primary_ink)
                                .absolute()
                                .right_1p5()
                                .top_1p5()
                                .flex()
                                .size_6()
                                .items_center()
                                .justify_center()
                                .rounded_full(),
                        )
                        .child(BookmarkIcon::new().look(Look::new().size_3p5()))
                        .child(div().look(Look::new().sr_only()).child("In the collection")),
                )
            })
    }
}
