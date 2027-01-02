use gpui::{Bounds, Corners, ImageSource, ImgResourceLoader, Role, canvas, point, size};
use ndekoui_gpui::cropper::CropArea;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowLeftIcon, CircleUserRoundIcon, XIcon, ZoomInIcon, ZoomOutIcon};
use ndekoui_gpui::motion::{Spring, SpringOptions};
use ndekoui_gpui::paint::{natural_size, source_of};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{Frames, now_ms};

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogTitle, InitialFocusTarget, InteractionType,
};
use crate::components::ui::slider::Slider;

/// The part of a picture that was kept.
#[derive(Clone, PartialEq)]
struct Cropped {
    source: String,
    area: CropArea,
}

fn paint_cropped(cropped: &Cropped, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let ImageSource::Resource(resource) = source_of(&cropped.source) else {
        return;
    };
    let Some(Ok(image)) = window.use_asset::<ImgResourceLoader>(&resource, cx) else {
        return;
    };
    let area = cropped.area;
    let (natural_width, natural_height) = natural_size(&cropped.source, &image);
    let scale = f32::from(bounds.size.width) / area.width as f32;
    let left = px(area.x as f32 * scale);
    let top = px(area.y as f32 * scale);
    let width = px(natural_width * scale);
    let height = px(natural_height * scale);
    let origin = bounds.origin - point(left, top);
    let whole = Bounds::new(origin, size(width, height));
    let corners = Corners::all(bounds.size.width / 2.0);
    let _ = window.paint_image(bounds, whole, corners, image, 0, false);
}

fn cropped_picture(cropped: Cropped) -> impl IntoElement {
    let paint = move |bounds, (), window: &mut Window, cx: &mut App| {
        paint_cropped(&cropped, bounds, window, cx);
    };
    canvas(|_, _, _| (), paint).size_full()
}

const ZOOM_SPRING: SpringOptions = SpringOptions {
    rest_speed: Some(0.01),
    rest_delta: Some(0.001),
    ..SpringOptions::physical(400.0, 40.0, 1.0)
};

#[derive(Clone, Copy)]
struct ZoomSpring {
    value: Signal<f64>,
    glide: CopyValue<Option<(Spring, f64)>>,
    settling: Signal<Option<Task>>,
}

impl ZoomSpring {
    fn value(&self) -> f64 {
        let value = self.value;
        value()
    }

    fn jump(&self, next: f64) {
        self.stop();
        let value = self.value;
        value.set(next);
    }

    fn set(&self, target: f64) {
        let velocity = self.velocity();
        self.stop();
        let from = *self.value.peek();
        let spring = Spring::new(&ZOOM_SPRING, from, target, velocity);
        let started_at = now_ms();
        let glide = self.glide;
        glide.set(Some((spring, started_at)));
        let task = spawn(settle(*self, spring));
        let settling = self.settling;
        settling.set(Some(task));
    }

    fn velocity(&self) -> f64 {
        let glide = *self.glide.peek();
        let Some((spring, started_at)) = glide else {
            return 0.0;
        };
        let elapsed = now_ms() - started_at;
        spring.velocity(elapsed)
    }

    fn stop(&self) {
        let settling = self.settling;
        let running = std::mem::take(&mut *settling.write());
        if let Some(running) = running {
            running.cancel();
        }
        let glide = self.glide;
        glide.set(None);
    }
}

async fn settle(zoom: ZoomSpring, spring: Spring) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let time = elapsed.max(0.0);
        let sample = spring.sample(time);
        let value = zoom.value;
        value.set(sample.value);
        if sample.is_done {
            let glide = zoom.glide;
            glide.set(None);
            return;
        }
    }
}

#[track_caller]
fn use_zoom_spring(window: &mut Window, cx: &mut App, initial: f64) -> ZoomSpring {
    let value = use_signal(window, cx, || initial);
    let glide = use_hook(window, cx, || CopyValue::new(None));
    let settling = use_signal(window, cx, || None);
    ZoomSpring {
        value,
        glide,
        settling,
    }
}

const ACCEPTED_TYPES: &str = "image/*";

const MIN_ZOOM: f64 = 1.0;

const MAX_ZOOM: f64 = 3.0;

const ZOOM_STEP: f64 = 0.1;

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

pub struct FileUpload14 {
    key: Key,
}

component!(FileUpload14);
ndekoui_gpui::default_new!(FileUpload14);

#[allow(dead_code)]
impl FileUpload14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FileUpload14 {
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
        let apply_crop = move |_| {
            is_dialog_open.set(false);
            let ready = preview_to_crop.clone().zip(crop_area());
            let Some((source, area)) = ready else {
                return;
            };
            cropped.set(Some(Cropped { source, area }));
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
                                .data("dragging=true", presence_of(is_dragging()).is_some())
                                .data("filled", presence_of(has_cropped_image).is_some())
                                .data("filled=true", presence_of(has_cropped_image).is_some())
                                .aria_label(avatar_action_of(has_cropped_image))
                                .map(|parent| {
                                    if let Some(cropped) = cropped() {
                                        return parent.child(
                                            div()
                                                .look(Look::new().size_full())
                                                .role(Role::Image)
                                                .aria_label("Your avatar")
                                                .child(cropped_picture(cropped)),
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
