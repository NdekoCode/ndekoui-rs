use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::icons::{ArrowLeftIcon, BookmarkIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{Picture, Studio};
use super::picture::PALETTES;
use super::picture_view::Drawing;

fn save_label_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "Saved, remove";
    }
    "Save to collection"
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowRight" => 1,
        "ArrowLeft" => -1,
        _ => 0,
    }
}

fn focus_on_mount(event: FocusHandle) {
    let node = event;
    spawn(async move {
        control::focus(&node);
    });
}

struct Fact {
    key: Key,
    label: &'static str,
    value: String,
}

component!(Fact);

impl Fact {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: String::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }
}

impl RenderOnce for Fact {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, value, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .justify_between()
                    .gap_3()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child(label),
            )
            .child(
                div()
                    .look(Look::new().font_weight(FontWeight::MEDIUM).tabular())
                    .child(value),
            )
    }
}

struct Detail {
    key: Key,
    picture: Picture,
    studio: Signal<Studio>,
}

component!(Detail);

impl Detail {
    #[track_caller]
    pub fn new(picture: Picture, studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            picture,
            studio,
        }
    }
}

impl RenderOnce for Detail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            picture, studio, ..
        } = self;

        let studio = studio;
        let id = picture.id;
        let recipe = picture.recipe;
        let seed = picture.seed;
        let is_saved = picture.is_saved;
        let prompt = picture.prompt.clone();
        let can_vary = studio.read().can_vary();
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1())
                    .child(
                        Button::new()
                            .look(Look::new().ml_neg_2().mr_auto())
                            .variant(ButtonVariant::Ghost)
                            .on_click({
                                let studio = studio.clone();
                                move |_| studio.write().close()
                            })
                            .child(ArrowLeftIcon::new())
                            .child("Back"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label("Previous picture")
                            .on_click({
                                let studio = studio.clone();
                                move |_| studio.write().step(-1)
                            })
                            .child(ChevronLeftIcon::new()),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label("Next picture")
                            .on_click({
                                let studio = studio.clone();
                                move |_| studio.write().step(1)
                            })
                            .child(ChevronRightIcon::new()),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .items_start()
                            .gap_6()
                            .at_container(px(768.0), |look| {
                                look.grid_columns(&[Track::Fr(1.0), Track::Rem(17.0)])
                            }),
                    )
                    .child(
                        Drawing::new(picture).look(
                            Look::new()
                                .block()
                                .max_h(vh(65.0))
                                .max_w_full()
                                .rounded(theme().radius_xl),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_base()
                                            .line_height(rems(1.5))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(prompt),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.03))
                                            .flex()
                                            .flex_col()
                                            .gap_2()
                                            .rounded(theme().radius_lg)
                                            .p_3(),
                                    )
                                    .child(
                                        Fact::new()
                                            .label("Style")
                                            .value(recipe.style.label().to_string()),
                                    )
                                    .child(
                                        Fact::new()
                                            .label("Palette")
                                            .value(PALETTES[recipe.palette].0.to_string()),
                                    )
                                    .child(
                                        Fact::new()
                                            .label("Shape")
                                            .value(recipe.ratio.id().to_string()),
                                    )
                                    .child(
                                        Fact::new()
                                            .label("Detail")
                                            .value(recipe.detail.to_string()),
                                    )
                                    .child(Fact::new().label("Seed").value(seed.to_string())),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_2())
                                    .child(
                                        Button::new()
                                            .disabled(!can_vary)
                                            .on_click({
                                                let studio = studio.clone();
                                                move |_| studio.write().make_variations()
                                            })
                                            .child("Make 4 variations"),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Outline)
                                            .aria_pressed(is_saved)
                                            .on_click({
                                                let studio = studio.clone();
                                                move |_| studio.write().toggle_saved(id)
                                            })
                                            .child(BookmarkIcon::new())
                                            .child(save_label_of(is_saved)),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Outline)
                                            .on_click({
                                                let studio = studio.clone();
                                                move |_| studio.write().reuse()
                                            })
                                            .child("Reuse prompt and settings"),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().text_color(theme().destructive_ink))
                                            .variant(ButtonVariant::Ghost)
                                            .on_click(move |_| studio.write().remove())
                                            .child("Delete picture"),
                                    ),
                            ),
                    ),
            )
    }
}

pub struct Viewer {
    key: Key,
    studio: Signal<Studio>,
}

component!(Viewer);

#[allow(dead_code)]
impl Viewer {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for Viewer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let picture = studio.read().open_picture();
        let walk = {
            let studio = studio.clone();
            move |event: KeyDownEvent| {
                let step = step_of(&html::key_of(&event).to_string());
                if step != 0 {
                    studio.write().step(step);
                }
            }
        };
        html::tag()
            .look(Look::new())
            .role(Role::Region)
            .aria_label("Picture")
            .tabindex(-1)
            .on_mounted(focus_on_mount)
            .on_key_down(walk)
            .when_some(picture, |parent, picture| {
                parent.child(Detail::new(picture, studio))
            })
    }
}
