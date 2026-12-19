use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::cropper::CropArea;
use ndekoui_dioxus::icons::{ArrowLeftIcon, CircleUserRoundIcon, XIcon, ZoomInIcon, ZoomOutIcon};
use ndekoui_dioxus::motion::{Spring, SpringOptions};
use ndekoui_dioxus::time::{Frames, now_ms};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::cropper::{Cropper, CropperCropArea, CropperDescription, CropperImage};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogTitle, InitialFocusTarget, InteractionType,
};
use crate::components::ui::slider::Slider;

/// Receives an image's address and the area to keep, draws that part of
/// the image on a canvas and sends a `blob:` URL of it as a PNG, null when
/// the image cannot be read.
const CROP_IMAGE: &str = r#"
const [url, x, y, width, height] = await dioxus.recv();
const loadImage = () => new Promise((resolve, reject) => {
  const image = new Image();
  image.addEventListener("load", () => resolve(image));
  image.addEventListener("error", reject);
  image.crossOrigin = "anonymous";
  image.src = url;
});
const cropImage = async () => {
  const image = await loadImage();
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext("2d");
  if (!context) {
    return null;
  }
  context.drawImage(image, x, y, width, height, 0, 0, width, height);
  return new Promise((resolve) => canvas.toBlob(resolve, "image/png"));
};
let blob = null;
try {
  blob = await cropImage();
} catch {
  blob = null;
}
if (!blob) {
  dioxus.send(null);
} else {
  dioxus.send(URL.createObjectURL(blob));
}
"#;

/// Receives a `blob:` URL and revokes it.
const REVOKE_URL: &str = r#"
const url = await dioxus.recv();
URL.revokeObjectURL(url);
"#;

/// `croppedBlobOf`, as an address: a `blob:` URL of the part `area` of the
/// image at `url` as a PNG, none when the image cannot be read.
async fn cropped_url_of(url: String, area: CropArea) -> Option<String> {
    let mut script = document::eval(CROP_IMAGE);
    let message = (url, area.x, area.y, area.width, area.height);
    script.send(message).ok()?;
    let made = script.recv::<Option<String>>().await;
    made.ok().flatten()
}

fn revoke(url: String) {
    let script = document::eval(REVOKE_URL);
    let _ = script.send(url);
}

/// Puts `next` as the cropped image's address, revoking the one it
/// replaces, as React's effect revokes it.
fn replace_cropped_url(mut cropped_url: Signal<Option<String>>, next: Option<String>) {
    let previous = cropped_url.replace(next);
    if let Some(previous) = previous {
        revoke(previous);
    }
}

/// The address of the cropped image, revoked when the item goes.
fn use_cropped_url() -> Signal<Option<String>> {
    let cropped_url = use_signal(|| None::<String>);
    use_drop(move || {
        let kept = cropped_url.try_peek().map(|url| url.clone());
        if let Ok(Some(url)) = kept {
            revoke(url);
        }
    });
    cropped_url
}

/// The zoom's spring, over `useSpring`'s own rest thresholds.
const ZOOM_SPRING: SpringOptions = SpringOptions {
    rest_speed: Some(0.01),
    rest_delta: Some(0.001),
    ..SpringOptions::physical(400.0, 40.0, 1.0)
};

/// The zoom as motion's `useSpring` moves it, followed as
/// `useMotionValueEvent(spring, 'change', setZoom)` follows it: `set`
/// springs there from where it is, at its speed, and `jump` puts it there
/// at once.
#[derive(Clone, Copy)]
struct ZoomSpring {
    value: Signal<f64>,
    /// The spring under way, with the time it began.
    glide: CopyValue<Option<(Spring, f64)>>,
    settling: Signal<Option<Task>>,
}

impl ZoomSpring {
    /// The zoom, followed as it moves.
    fn value(&self) -> f64 {
        let value = self.value;
        value()
    }

    fn jump(&self, next: f64) {
        self.stop();
        let mut value = self.value;
        value.set(next);
    }

    fn set(&self, target: f64) {
        let velocity = self.velocity();
        self.stop();
        let from = *self.value.peek();
        let spring = Spring::new(&ZOOM_SPRING, from, target, velocity);
        let started_at = now_ms();
        let mut glide = self.glide;
        glide.set(Some((spring, started_at)));
        let task = spawn(settle(*self, spring));
        let mut settling = self.settling;
        settling.set(Some(task));
    }

    /// The speed of the spring under way, in zoom per second.
    fn velocity(&self) -> f64 {
        let glide = *self.glide.peek();
        let Some((spring, started_at)) = glide else {
            return 0.0;
        };
        let elapsed = now_ms() - started_at;
        spring.velocity(elapsed)
    }

    fn stop(&self) {
        let mut settling = self.settling;
        let running = settling.take();
        if let Some(running) = running {
            running.cancel();
        }
        let mut glide = self.glide;
        glide.set(None);
    }
}

/// Moves the zoom along the spring, a frame at a time, until it is done.
async fn settle(zoom: ZoomSpring, spring: Spring) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let time = elapsed.max(0.0);
        let sample = spring.sample(time);
        let mut value = zoom.value;
        value.set(sample.value);
        if sample.is_done {
            let mut glide = zoom.glide;
            glide.set(None);
            return;
        }
    }
}

/// `useSpring(initial)` with the zoom's spring.
fn use_zoom_spring(initial: f64) -> ZoomSpring {
    let value = use_signal(|| initial);
    let glide = use_hook(|| CopyValue::new(None));
    let settling = use_signal(|| None);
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

const DROP_AREA: &str = "relative flex size-16 cursor-pointer items-center justify-center overflow-hidden rounded-full outline-none group hairline-border border-dashed border-foreground/20 transition-[background-color,border-color,scale] duration-200 ease-(--ease-out-strong) data-dragging:scale-[1.04] motion-reduce:data-dragging:scale-100 active:scale-[0.97] motion-reduce:active:scale-100 hover:bg-foreground/[0.025] data-dragging:border-primary/50 data-dragging:bg-primary/[0.04] focus-visible:ring-[3px] focus-visible:ring-ring/25 has-disabled:pointer-events-none has-disabled:opacity-50 data-filled:border-solid data-filled:border-border";

const AVATAR_ICON: &str = "text-muted-foreground size-4 transition-transform duration-200 ease-(--ease-out-strong) group-data-dragging:-translate-y-0.5 motion-reduce:group-data-dragging:translate-y-0";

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

fn background_of(url: &str) -> String {
    format!("background-image:url({url})")
}

fn first_value_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

fn preview_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    image.preview.clone()
}

/// `jumpToZoom`: the slider and the zoom go to `next_zoom` at once.
fn jump_to_zoom(mut target_zoom: Signal<f64>, zoom_spring: ZoomSpring, next_zoom: f64) {
    target_zoom.set(next_zoom);
    zoom_spring.jump(next_zoom);
}

/// A round avatar slot: a picked or dropped image opens a dialog to drag
/// and zoom it under a crop area, and the part kept becomes the avatar.
#[component]
pub fn FileUpload14() -> Element {
    let cropped_url = use_cropped_url();
    let mut is_dialog_open = use_signal(|| false);
    let mut crop_area = use_signal(|| None::<CropArea>);
    let mut target_zoom = use_signal(|| MIN_ZOOM);
    let apply_button_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let zoom_spring = use_zoom_spring(MIN_ZOOM);
    let start_cropping = use_callback(move |_added: Vec<FileWithPreview>| {
        crop_area.set(None);
        jump_to_zoom(target_zoom, zoom_spring, MIN_ZOOM);
        is_dialog_open.set(true);
    });
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        on_files_added: Some(start_cropping),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let is_dragging = upload.is_dragging;
    let preview_url = preview_of(&upload.files.read());
    let has_preview = preview_url.is_some();
    let has_cropped_image = cropped_url().is_some();
    let slider_value = vec![target_zoom()];
    let thumb_labels = vec!["Zoom".to_string()];
    let focus_id = apply_button_id.clone();
    let focus_apply_button = use_callback(move |_: Option<InteractionType>| {
        let target_id = focus_id.clone();
        InitialFocusTarget::Element(target_id)
    });
    let change_zoom_from_slider = move |values: Vec<f64>| {
        let next_zoom = first_value_of(&values);
        if should_reduce_motion() {
            jump_to_zoom(target_zoom, zoom_spring, next_zoom);
            return;
        }
        target_zoom.set(next_zoom);
        zoom_spring.set(next_zoom);
    };
    let preview_to_crop = preview_url.clone();
    let apply_crop = move |_| {
        let preview = preview_to_crop.clone();
        let ready = preview.zip(crop_area());
        let Some((url, area)) = ready else {
            is_dialog_open.set(false);
            return;
        };
        spawn(async move {
            let made = cropped_url_of(url, area).await;
            is_dialog_open.set(false);
            let Some(made) = made else {
                return;
            };
            replace_cropped_url(cropped_url, Some(made));
        });
    };

    rsx! {
        div { class: "flex flex-col items-center gap-2",
            div { class: "relative inline-flex",
                button {
                    r#type: "button",
                    class: DROP_AREA,
                    onclick: move |_| actions.open_file_dialog(),
                    ondragenter: move |event| actions.handle_drag_enter(event),
                    ondragleave: move |event| actions.handle_drag_leave(event),
                    ondragover: move |event| actions.handle_drag_over(event),
                    ondrop: move |event| actions.handle_drop(event),
                    "data-dragging": presence_of(is_dragging()),
                    "data-filled": presence_of(has_cropped_image),
                    aria_label: avatar_action_of(has_cropped_image),
                    if let Some(url) = cropped_url() {
                        div {
                            role: "img",
                            aria_label: "Your avatar",
                            class: "size-full bg-cover bg-center",
                            style: background_of(&url),
                        }
                    } else {
                        CircleUserRoundIcon { class: AVATAR_ICON }
                    }
                }
                if has_cropped_image {
                    Button {
                        size: ButtonSize::Icon,
                        onclick: move |_| replace_cropped_url(cropped_url, None),
                        aria_label: "Remove image",
                        class: "border-background absolute -end-1 -top-1 size-6 border-2 ring-0",
                        XIcon { class: "size-3.5" }
                    }
                }
                input {
                    r#type: "file",
                    accept: actions.accept(),
                    multiple: actions.multiple(),
                    "data-ndekoui-upload-input": actions.input_mark(),
                    onmounted: move |event| actions.on_input_mounted(event),
                    onchange: move |event| actions.handle_file_change(event),
                    class: "sr-only",
                    aria_label: "Upload image file",
                    tabindex: "-1",
                }
            }
            Dialog {
                open: is_dialog_open(),
                on_open_change: move |open: bool| is_dialog_open.set(open),
                DialogContent {
                    show_close_button: false,
                    initial_focus: focus_apply_button,
                    class: "gap-0 p-0 sm:max-w-140",
                    DialogDescription { class: "sr-only", "Drag the image and zoom to choose the part to keep." }
                    div { class: "flex items-center justify-between gap-2 p-4",
                        div { class: "flex items-center gap-2",
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Icon,
                                class: "text-muted-foreground -my-1",
                                onclick: move |_| is_dialog_open.set(false),
                                aria_label: "Cancel",
                                ArrowLeftIcon {}
                            }
                            DialogTitle { class: "text-base", "Crop image" }
                        }
                        Button {
                            id: apply_button_id,
                            class: "-my-1",
                            onclick: apply_crop,
                            disabled: !has_preview,
                            "Apply"
                        }
                    }
                    if let Some(url) = preview_url {
                        Cropper {
                            class: "h-96 rounded-none sm:h-120",
                            image: url,
                            zoom: zoom_spring.value(),
                            min_zoom: MIN_ZOOM,
                            max_zoom: MAX_ZOOM,
                            on_crop_change: move |area: Option<CropArea>| crop_area.set(area),
                            on_zoom_change: move |next_zoom: f64| jump_to_zoom(target_zoom, zoom_spring, next_zoom),
                            CropperDescription {}
                            CropperImage {}
                            CropperCropArea {}
                        }
                    }
                    div { class: "px-4 py-6",
                        div { class: "mx-auto flex w-full max-w-80 items-center gap-4",
                            ZoomOutIcon { class: "text-muted-foreground size-4 shrink-0" }
                            Slider {
                                value: slider_value,
                                min: MIN_ZOOM,
                                max: MAX_ZOOM,
                                step: ZOOM_STEP,
                                on_value_change: change_zoom_from_slider,
                                thumb_labels,
                            }
                            ZoomInIcon { class: "text-muted-foreground size-4 shrink-0" }
                        }
                    }
                }
            }
        }
    }
}
