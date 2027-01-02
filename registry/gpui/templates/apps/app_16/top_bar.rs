use gpui::KeyDownEvent;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::DownloadIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar_art::avatar_data_url;
use crate::components::ui::button::Button;
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::data::SIZES;
use super::model::Studio;

fn size_segments() -> Vec<Segment> {
    let labels = SIZES.into_iter().map(|(label, _)| label);
    labels.map(|label| Segment::new(label, label)).collect()
}

pub struct TopBar {
    key: Key,
    studio: Signal<Studio>,
}

component!(TopBar);

#[allow(dead_code)]
impl TopBar {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for TopBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let art = studio.read().art();
        let size = studio.read().size;
        let file_name = studio.read().file_name();
        let address = avatar_data_url(&art, size);
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap_3()
                    .px_4()
                    .py_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hidden()
                            .flex_shrink_0()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::SEMIBOLD)
                            .at_container(px(672.0), |look| look.block()),
                    )
                    .child("Avatar studio"),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .at_container(px(672.0), |look| look.ml_4().max_w_64()),
                    )
                    .on_key_down(move |_: KeyDownEvent| stop_propagation())
                    .child(
                        Input::new()
                            .aria_label("Name of the avatar")
                            .placeholder("Name")
                            .maxlength(40)
                            .value(art.seed.clone())
                            .on_value_change({
                                let studio = studio.clone();
                                move |name: String| studio.write().rename(name)
                            }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .ml_auto()
                            .hidden()
                            .items_center()
                            .gap_2()
                            .at_container(px(672.0), |look| look.flex()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Pixels"),
                    )
                    .child(
                        Segments::new()
                            .label("Size of the file")
                            .value(size.to_string())
                            .segments(size_segments())
                            .on_value_change(move |label: String| {
                                studio.write().change_size(&label)
                            }),
                    ),
            )
            .child(
                Button::new()
                    .href(address)
                    .download(file_name)
                    .child(DownloadIcon::new())
                    .child("Download SVG"),
            )
    }
}
