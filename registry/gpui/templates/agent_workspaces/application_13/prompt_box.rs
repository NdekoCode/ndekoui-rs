use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::file_drop::{FileData, FileInput, use_window_file_drop};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ArrowUpIcon, FileTextIcon, PaperclipIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Attachment, EMPTY_PROMPT_HINT, FULL_HINT, ModeId, ModelId};
use super::prompt_keys::{ModeKey, ModelKey};
use super::session::Hint;

const KILOBYTE: f64 = 1024.0;

const MEGABYTE: f64 = KILOBYTE * KILOBYTE;

/// Seven lines, then the text scrolls.
const FIELD_TALLEST_PX: f64 = 160.0;

fn shell_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .relative()
        .flex()
        .flex_col()
        .rounded(theme().radius_2xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn field_look() -> Look {
    Look::new()
        .using(|look, vars| look.max_h(vars.lh(8.0)).min_h(vars.lh(2.0)))
        .bg(transparent_black())
        .px_1p5()
        .py_1()
        .text_base()
        .line_height(relative(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_sm())
}

fn chip_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .flex()
        .h_7()
        .max_w_full()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_lg)
        .pl_2()
        .pr_1()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .starting(|look| look.scale(0.95).opacity(0.0))
}

fn chip_remove_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_5()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.07))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
}

fn hint_text_of(hint: Hint) -> &'static str {
    match hint {
        Hint::None => "",
        Hint::Empty => EMPTY_PROMPT_HINT,
        Hint::Full => FULL_HINT,
    }
}

fn format_bytes(bytes: f64) -> String {
    if bytes < MEGABYTE {
        let ratio = bytes / KILOBYTE;
        let rounded = ratio.round();
        let kilobytes = rounded.max(1.0);
        return format!("{kilobytes} KB");
    }
    let megabytes = bytes / MEGABYTE;
    format!("{megabytes:.1} MB")
}

fn is_send_key(event: &KeyDownEvent) -> bool {
    let is_enter = html::key_of(event) == WebKey::Enter;
    let is_new_line = event.keystroke.modifiers.shift;
    let is_composing = html::is_composing(event);
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

struct AttachmentChip {
    key: Key,
    attachment: Attachment,
    on_remove: EventHandler<String>,
}

component!(AttachmentChip);

impl AttachmentChip {
    #[track_caller]
    pub fn new(attachment: Attachment) -> Self {
        Self {
            key: Key::here(),
            attachment,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for AttachmentChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            attachment,
            on_remove,
            ..
        } = self;

        let size = format_bytes(attachment.bytes);
        let id = attachment.id.clone();
        div()
            .look(chip_look())
            .child(
                FileTextIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .size_3p5()
                        .flex_shrink_0(),
                ),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().truncate())
                    .child(attachment.name.clone()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .tabular(),
                    )
                    .child(size),
            )
            .child(
                html::button()
                    .look(chip_remove_look())
                    .aria_label(format!("Remove {}", attachment.name))
                    .on_click(move |_| on_remove.call(id.clone()))
                    .child(XIcon::new().look(Look::new().size_3())),
            )
    }
}

struct HintLine {
    key: Key,
    id: String,
    hint: Hint,
    refusals: u32,
}

component!(HintLine);

impl HintLine {
    #[track_caller]
    pub fn new(hint: Hint) -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            hint,
            refusals: 0,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn refusals(mut self, refusals: u32) -> Self {
        self.refusals = refusals;
        self
    }
}

impl RenderOnce for HintLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id, hint, refusals, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let target = id.clone();
        use_reactive_effect(window, cx, (refusals,), move |(_count,)| {
            if should_reduce_motion() {
                return;
            }
            page::shake(&target);
        });
        html::tag()
            .look(
                Look::new()
                    .text_color(theme().destructive_ink)
                    .px_1p5()
                    .pt_2()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(hint_text_of(hint))
            .carried(page::shaken(&id))
    }
}

pub struct PromptBox {
    key: Key,
    draft: String,
    attachments: Vec<Attachment>,
    model: ModelId,
    mode: ModeId,
    hint: Hint,
    refusals: u32,
    pressed: Option<&'static str>,
    on_type: EventHandler<String>,
    on_send: EventHandler<()>,
    on_attach: EventHandler<Vec<Attachment>>,
    on_detach: EventHandler<String>,
    on_model_change: EventHandler<ModelId>,
    on_mode_change: EventHandler<ModeId>,
}

component!(PromptBox);

#[allow(dead_code)]
impl PromptBox {
    #[track_caller]
    pub fn new(attachments: Vec<Attachment>, model: ModelId, mode: ModeId, hint: Hint) -> Self {
        Self {
            key: Key::here(),
            draft: String::new(),
            attachments,
            model,
            mode,
            hint,
            refusals: 0,
            pressed: None,
            on_type: Callback::new(|_| {}),
            on_send: Callback::new(|_| {}),
            on_attach: Callback::new(|_| {}),
            on_detach: Callback::new(|_| {}),
            on_model_change: Callback::new(|_| {}),
            on_mode_change: Callback::new(|_| {}),
        }
    }

    pub fn draft(mut self, draft: impl Into<String>) -> Self {
        self.draft = draft.into();
        self
    }

    pub fn refusals(mut self, refusals: u32) -> Self {
        self.refusals = refusals;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_type(mut self, on_type: impl Fn(String) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(()) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }

    pub fn on_attach(mut self, on_attach: impl Fn(Vec<Attachment>) + 'static) -> Self {
        self.on_attach = Callback::new(on_attach);
        self
    }

    pub fn on_detach(mut self, on_detach: impl Fn(String) + 'static) -> Self {
        self.on_detach = Callback::new(on_detach);
        self
    }

    pub fn on_model_change(mut self, on_model_change: impl Fn(ModelId) + 'static) -> Self {
        self.on_model_change = Callback::new(on_model_change);
        self
    }

    pub fn on_mode_change(mut self, on_mode_change: impl Fn(ModeId) + 'static) -> Self {
        self.on_mode_change = Callback::new(on_mode_change);
        self
    }
}

impl RenderOnce for PromptBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            draft,
            attachments,
            model,
            mode,
            hint,
            refusals,
            pressed,
            on_type,
            on_send,
            on_attach,
            on_detach,
            on_model_change,
            on_mode_change,
            ..
        } = self;

        let hint_id = use_id(window, cx);
        let picker = use_window_file_drop(window, cx, true);
        let picked_count = use_signal(window, cx, || 0_u32);
        let has_hint = hint != Hint::None;
        let has_attachments = !attachments.is_empty();
        let is_attach_pressed = pressed == Some("attach");
        let is_send_pressed = pressed == Some("send");
        let attach_look = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_attach_pressed),
        ]);
        let send_look = cn([Look::new().ml_auto(), pressed_solid_of(is_send_pressed)]);
        let send_from_keys = {
            let on_send = on_send.clone();
            move |event: KeyDownEvent| {
                if !is_send_key(&event) {
                    return;
                }
                prevent_default();
                on_send.call(());
            }
        };
        let attach_picked = move |files: Vec<FileData>| {
            if files.is_empty() {
                return;
            }
            let mut added = Vec::new();
            for file in files.iter() {
                let number = *picked_count.peek() + 1;
                picked_count.set(number);
                added.push(Attachment {
                    id: format!("picked-{number}"),
                    name: file.name(),
                    bytes: file.size() as f64,
                });
            }
            on_attach.call(added);
        };
        html::tag()
            .look(shell_look())
            .data("solid=prompt", true)
            .child(AnimatedSize::new().when(has_attachments, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_wrap().gap_1p5().pb_2())
                        .role(Role::List)
                        .aria_label("Attached files")
                        .children(attachments.into_iter().map(|attachment| {
                            AttachmentChip::new(attachment.clone())
                                .key(attachment.id.clone())
                                .on_remove({
                                    let on_detach = on_detach.clone();
                                    move |event| on_detach.call(event)
                                })
                        })),
                )
            }))
            .child(
                html::textarea()
                    .look(field_look())
                    .data("prompt-field", true)
                    .value(draft)
                    .rows(2)
                    .grows_to(FIELD_TALLEST_PX)
                    .aria_label("What the agent should do")
                    .aria_invalid(has_hint)
                    .placeholder("Describe a task, or pick one under this field")
                    .on_input(move |event| on_type.call(event.value()))
                    .on_key_down(send_from_keys),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_1p5()
                            .pt_2(),
                    )
                    .child(
                        Button::new()
                            .look(attach_look)
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Attach files")
                            .on_click(move |_| picker.open_picker())
                            .child(PaperclipIcon::new()),
                    )
                    .child(
                        FileInput::new(picker)
                            .multiple(true)
                            .on_change(attach_picked),
                    )
                    .child(
                        ModelKey::new(model)
                            .on_value_change(move |event| on_model_change.call(event)),
                    )
                    .child(
                        ModeKey::new(mode).on_value_change(move |event| on_mode_change.call(event)),
                    )
                    .child(
                        Button::new()
                            .look(send_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_send.call(()))
                            .child("Start")
                            .child(ArrowUpIcon::new()),
                    ),
            )
            .when(has_hint, |parent| {
                parent.child(HintLine::new(hint).id(hint_id).refusals(refusals))
            })
    }
}
