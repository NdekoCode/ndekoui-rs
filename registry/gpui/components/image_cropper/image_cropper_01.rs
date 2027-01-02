use gpui::Role;
use ndekoui_gpui::cropper::CropArea;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowLeftIcon, CircleUserRoundIcon, XIcon, ZoomInIcon, ZoomOutIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogTitle, InitialFocusTarget, InteractionType,
};
use crate::components::ui::slider::Slider;

use super::parts::cropped_image::{Cropped, cropped_picture};
use super::parts::zoom_spring::{ZoomSpring, use_zoom_spring};

const ACCEPTED_TYPES: &str = "image/*";

const MIN_ZOOM: f64 = 1.0;

const MAX_ZOOM: f64 = 3.0;

const ZOOM_STEP: f64 = 0.1;

/// Half of the round drop area.
const AVATAR_RADIUS: Pixels = px(32.0);

fn drop_area_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .size_16()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded_full()
        .group("group")
        .hairline_border()
        .border_dashed()
        .border_color(theme().foreground.opacity(0.2))
        .transition(Moves::COLORS | Moves::MOVE, 200, Curve::OutStrong)
        .hover(|look| look.bg(theme().foreground.opacity(0.025)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
        .has_data("disabled", |look| look.pointer_events_none().opacity(0.5))
        .when_data("dragging", |look| {
            look.scale(1.04)
                .border_color(theme().primary.opacity(0.5))
                .bg(theme().primary.opacity(0.04))
        })
        .when_data("filled", |look| look.border_color(theme().border))
        .motion_reduce(|look| {
            look.active(|look| look.scale(1.0))
                .when_data("dragging", |look| look.scale(1.0))
        })
}

fn avatar_icon_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .group_data("group", "dragging", |look| look.translate_y(rems(-0.125)))
        .motion_reduce(|look| {
            look.group_data("group", "dragging", |look| look.translate_y(px(0.0)))
        })
}

fn presence_of(is_present: bool) -> Option<&'static str> {
    if is_present {
        return Some("true");
    }
    None
}

fn avatar_action_of(has_image: bool) -> &'static str {
    if has_image {
        return "Change image";
    }
    "Upload image"
}

fn first_value_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

fn preview_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    image.preview.clone()
}

fn jump_to_zoom(target_zoom: Signal<f64>, zoom_spring: ZoomSpring, next_zoom: f64) {
    target_zoom.set(next_zoom);
    zoom_spring.jump(next_zoom);
}

pub struct ImageCropper01 {
    key: Key,
}

component!(ImageCropper01);
ndekoui_gpui::default_new!(ImageCropper01);

#[allow(dead_code)]
impl ImageCropper01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageCropper01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cropped = use_signal(window, cx, || None::<Cropped>);
        let is_dialog_open = use_signal(window, cx, || false);
        let crop_area = use_signal(window, cx, || None::<CropArea>);
        let target_zoom = use_signal(window, cx, || MIN_ZOOM);
        let apply_button_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let zoom_spring = use_zoom_spring(window, cx, MIN_ZOOM);
        let start_cropping = use_callback(window, cx, {
            let crop_area = crop_area.clone();
            let is_dialog_open = is_dialog_open.clone();
            let target_zoom = target_zoom.clone();
            let zoom_spring = zoom_spring.clone();
            move |_added: Vec<FileWithPreview>| {
                crop_area.set(None);
                jump_to_zoom(target_zoom, zoom_spring, MIN_ZOOM);
                is_dialog_open.set(true);
            }
        });
        let options = FileUploadOptions {
            accept: ACCEPTED_TYPES.to_owned(),
            on_files_added: Some(start_cropping),
            ..FileUploadOptions::default()
        };
        let (upload, actions) = use_file_upload(window, cx, options);
        let is_dragging = upload.is_dragging;
        let preview_url = preview_of(&upload.files.read());
        let has_preview = preview_url.is_some();
        let has_cropped_image = cropped.read().is_some();
        let slider_value = vec![target_zoom()];
        let thumb_labels = vec!["Zoom".to_string()];
        let focus_id = apply_button_id.clone();
        let focus_apply_button = use_callback(window, cx, move |_: Option<InteractionType>| {
            let target_id = focus_id.clone();
            InitialFocusTarget::Element(target_id)
        });
        let change_zoom_from_slider = {
            let target_zoom = target_zoom.clone();
            let zoom_spring = zoom_spring.clone();
            move |values: Vec<f64>| {
                let next_zoom = first_value_of(&values);
                if should_reduce_motion() {
                    jump_to_zoom(target_zoom, zoom_spring, next_zoom);
                    return;
                }
                target_zoom.set(next_zoom);
                zoom_spring.set(next_zoom);
            }
        };
        let preview_to_crop = preview_url.clone();
        let apply_crop = {
            let crop_area = crop_area.clone();
            let cropped = cropped.clone();
            let is_dialog_open = is_dialog_open.clone();
            move |_| {
                let preview = preview_to_crop.clone();
                let ready = preview.zip(crop_area());
                is_dialog_open.set(false);
                let Some((source, area)) = ready else {
                    return;
                };
                cropped.set(Some(Cropped { source, area }));
            }
        };

        div()
            .look(Look::new().flex().flex_col().items_center().gap_2())
            .child(
                div()
                    .look(Look::new().relative().flex())
                    .child(
                        actions.drop_area(
                            html::button()
                                .look(drop_area_look())
                                .on_click(move |_| actions.open_file_dialog())
                                .data("dragging", presence_of(is_dragging()).is_some())
                                .data("filled", presence_of(has_cropped_image).is_some())
                                .aria_label(avatar_action_of(has_cropped_image))
                                .map(|parent| {
                                    if let Some(cropped) = cropped() {
                                        return parent.child(
                                            div()
                                                .look(Look::new().size_full())
                                                .role(Role::Image)
                                                .aria_label("Your avatar")
                                                .child(cropped_picture(cropped, AVATAR_RADIUS)),
                                        );
                                    }
                                    parent
                                        .child(CircleUserRoundIcon::new().look(avatar_icon_look()))
                                }),
                        ),
                    )
                    .when(has_cropped_image, |parent| {
                        parent.child(
                            Button::new()
                                .look(
                                    Look::new()
                                        .border_color(theme().background)
                                        .absolute()
                                        .right_neg_1()
                                        .top_neg_1()
                                        .size_6()
                                        .border_2()
                                        .ring_width(px(0.0)),
                                )
                                .size(ButtonSize::Icon)
                                .on_click(move |_| cropped.set(None))
                                .aria_label("Remove image")
                                .child(XIcon::new().look(Look::new().size_3p5())),
                        )
                    }),
            )
            .child(
                Dialog::new()
                    .open(is_dialog_open())
                    .on_open_change({
                        let is_dialog_open = is_dialog_open.clone();
                        move |open: bool| is_dialog_open.set(open)
                    })
                    .child(
                        DialogContent::new()
                            .look(Look::new().gap_0().p_0().sm(|look| look.max_w(rems(35.0))))
                            .show_close_button(false)
                            .initial_focus(Callback::new(move |event| {
                                focus_apply_button.call(event)
                            }))
                            .child(
                                DialogDescription::new()
                                    .look(Look::new().sr_only())
                                    .child("Drag the image and zoom to choose the part to keep."),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_2()
                                            .p_4(),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_center().gap_2())
                                            .child(
                                                Button::new()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .my_neg_1(),
                                                    )
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Icon)
                                                    .on_click(move |_| is_dialog_open.set(false))
                                                    .aria_label("Cancel")
                                                    .child(ArrowLeftIcon::new()),
                                            )
                                            .child(
                                                DialogTitle::new()
                                                    .look(
                                                        Look::new()
                                                            .text_base()
                                                            .line_height(rems(1.5)),
                                                    )
                                                    .child("Crop image"),
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().my_neg_1())
                                            .id(apply_button_id)
                                            .on_click(apply_crop)
                                            .disabled(!has_preview)
                                            .child("Apply"),
                                    ),
                            )
                            .when_some(preview_url, |parent, url| {
                                parent.child(
                                    Cropper::new()
                                        .look(
                                            Look::new()
                                                .h_96()
                                                .rounded_none()
                                                .sm(|look| look.h(rems(30.0))),
                                        )
                                        .image(url)
                                        .zoom(zoom_spring.value())
                                        .min_zoom(MIN_ZOOM)
                                        .max_zoom(MAX_ZOOM)
                                        .on_crop_change(move |area: Option<CropArea>| {
                                            crop_area.set(area)
                                        })
                                        .on_zoom_change(move |next_zoom: f64| {
                                            jump_to_zoom(target_zoom, zoom_spring, next_zoom)
                                        })
                                        .child(CropperDescription::new())
                                        .child(CropperImage::new())
                                        .child(CropperCropArea::new()),
                                )
                            })
                            .child(
                                div().look(Look::new().px_4().py_6()).child(
                                    div()
                                        .look(
                                            Look::new()
                                                .mx_auto()
                                                .flex()
                                                .w_full()
                                                .max_w_80()
                                                .items_center()
                                                .gap_4(),
                                        )
                                        .child(
                                            ZoomOutIcon::new().look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .size_4()
                                                    .flex_shrink_0(),
                                            ),
                                        )
                                        .child(
                                            Slider::new()
                                                .value(slider_value)
                                                .min(MIN_ZOOM)
                                                .max(MAX_ZOOM)
                                                .step(ZOOM_STEP)
                                                .on_value_change(change_zoom_from_slider)
                                                .thumb_labels(thumb_labels),
                                        )
                                        .child(
                                            ZoomInIcon::new().look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .size_4()
                                                    .flex_shrink_0(),
                                            ),
                                        ),
                                ),
                            ),
                    ),
            )
    }
}
