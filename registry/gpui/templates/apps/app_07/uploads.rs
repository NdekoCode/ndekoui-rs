use gpui::{Empty, Role};
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::progress::{Progress, ProgressLabel};

use super::model::{Upload, size_words_of};
use super::parts::icon_of;
use super::store::{Store, act};

fn state_of(upload: &Upload) -> String {
    let size = size_words_of(upload.size);
    if upload.share == 0.0 {
        return format!("Waiting, {size}");
    }
    let percent = (upload.share * 100.0).round();
    format!("{percent}% of {size}")
}

struct UploadRow {
    key: Key,
    store: Store,
    upload: Upload,
}

component!(UploadRow);

impl UploadRow {
    #[track_caller]
    pub fn new(store: Store, upload: Upload) -> Self {
        Self {
            key: Key::here(),
            store,
            upload,
        }
    }
}

impl RenderOnce for UploadRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, upload, .. } = self;

        let id = upload.id;
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .py_1p5()
                    .svg_look(|look| look.size_4().flex_shrink_0()),
            )
            .child((icon_of(upload.kind)).draw().into_any_element())
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                                    .child(upload.name.clone()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex_shrink_0()
                                            .tabular(),
                                    )
                                    .child(state_of(&upload)),
                            ),
                    )
                    .child(
                        Progress::new().value(upload.share * 100.0).child(
                            ProgressLabel::new()
                                .look(Look::new().sr_only())
                                .child(format!("Upload of {}", upload.name)),
                        ),
                    ),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Cancel the upload of {}", upload.name))
                    .on_click(move |_| act(store, |cabinet| cabinet.cancel_upload(id)))
                    .child(XIcon::new()),
            )
    }
}

pub struct Uploads {
    key: Key,
    store: Store,
}

component!(Uploads);

#[allow(dead_code)]
impl Uploads {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Uploads {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let uploads = store.read().uploads.clone();
        let title = count_of(uploads.len(), "file", None);
        if !uploads.is_empty() {
            div()
                .look(
                    Look::new()
                        .bg(theme().popover)
                        .ring(theme().hairline, theme().border)
                        .absolute()
                        .left_3()
                        .right_3()
                        .bottom_3()
                        .z(10)
                        .flex()
                        .flex_col()
                        .rounded(theme().radius_xl)
                        .p_3()
                        .shadow_css(&[
                            BoxShadow::new(px(0.0), px(10.0), black().opacity(0.08))
                                .blur_radius(px(15.0))
                                .spread_radius(px(-3.0)),
                            BoxShadow::new(px(0.0), px(4.0), black().opacity(0.08))
                                .blur_radius(px(6.0))
                                .spread_radius(px(-4.0)),
                        ])
                        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::Default)
                        .motion_reduce(|look| look.starting(|look| look.translate_y(px(0.0))))
                        .at_container(px(896.0), |look| look.left_auto().w_80())
                        .starting(|look| look.translate_y(rems(0.5)).opacity(0.0)),
                )
                .role(Role::Region)
                .aria_label("Uploads")
                .child(
                    div()
                        .look(
                            Look::new()
                                .pb_1()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(format!("Uploading {title}")),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col())
                        .role(Role::List)
                        .children(uploads.into_iter().map(|upload| {
                            UploadRow::new(store, upload.clone()).key(upload.id.to_string())
                        })),
                )
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}
