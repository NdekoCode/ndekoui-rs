use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::file_drop::{FileData, FileInput, use_window_file_drop};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ArrowUpIcon, HourglassIcon, PaperclipIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::chips::{AttachmentChip, SkillChip, ToolChip};
use super::data::{
    Attachment, AttachmentKind, Effort, FULL_HINT, QUEUE_FULL_HINT, SkillId, ToolId,
};
use super::effort_ramp::EffortRamp;
use super::queue_tray::QueueTray;
use super::session::{Hint, Outgoing};
use super::tools_menu::ToolsMenu;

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
        .md(|look| look.text_size(px(13.0)))
}

fn hint_text_of(hint: Hint) -> &'static str {
    match hint {
        Hint::None => "",
        Hint::Attachments => FULL_HINT,
        Hint::Queue => QUEUE_FULL_HINT,
    }
}

fn kind_of(file: &FileData) -> AttachmentKind {
    let media_type = file.content_type().unwrap_or_default();
    if media_type.starts_with("image/") {
        return AttachmentKind::Photo;
    }
    AttachmentKind::File
}

fn is_send_key(event: &KeyDownEvent) -> bool {
    let is_enter = html::key_of(&event) == WebKey::Enter;
    let is_new_line = event.keystroke.modifiers.shift;
    let is_composing = html::is_composing(&event);
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

fn send_label_of(is_busy: bool) -> &'static str {
    if is_busy {
        return "Queue the message";
    }
    "Send the message"
}

fn send_key_of(is_busy: bool) -> &'static str {
    if is_busy {
        return "queue";
    }
    "send"
}

struct HintLine {
    key: Key,
    id: String,
    hint: Hint,
}

component!(HintLine);

impl HintLine {
    #[track_caller]
    pub fn new(hint: Hint) -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            hint,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }
}

impl RenderOnce for HintLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, hint, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let selector = format!("[id=\"{id}\"]");
        let is_mounted = use_signal(window, cx, || false);
        use_effect(window, cx, {
            let is_mounted = is_mounted.clone();
            move || {
                if !is_mounted() {
                    return;
                }
                if *should_reduce_motion.peek() {
                    return;
                }
                nudge_script(&selector.clone());
            }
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
            .on_mounted(move |_| is_mounted.set(true))
            .child(hint_text_of(hint))
            .carried(page::shaken(&id))
    }
}

pub struct Composer {
    key: Key,
    draft: String,
    placeholder: &'static str,
    can_send: bool,
    is_busy: bool,
    attachments: Vec<Attachment>,
    tool_ids: Vec<ToolId>,
    skill_ids: Vec<SkillId>,
    effort: Effort,
    queue: Vec<Outgoing>,
    hint: Hint,
    refusals: u32,
    pressed: Option<&'static str>,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
    on_attach: EventHandler<Vec<Attachment>>,
    on_detach: EventHandler<String>,
    on_toggle_tool: EventHandler<ToolId>,
    on_toggle_skill: EventHandler<SkillId>,
    on_effort_change: EventHandler<Effort>,
    on_remove_queued: EventHandler<usize>,
}

component!(Composer);

#[allow(dead_code)]
impl Composer {
    #[track_caller]
    pub fn new(
        attachments: Vec<Attachment>,
        tool_ids: Vec<ToolId>,
        skill_ids: Vec<SkillId>,
        queue: Vec<Outgoing>,
        hint: Hint,
    ) -> Self {
        Self {
            key: Key::here(),
            draft: String::new(),
            placeholder: "",
            can_send: false,
            is_busy: false,
            attachments,
            tool_ids,
            skill_ids,
            effort: 0,
            queue,
            hint,
            refusals: 0,
            pressed: None,
            on_draft_change: Callback::new(|_| {}),
            on_send: Callback::new(|_| {}),
            on_attach: Callback::new(|_| {}),
            on_detach: Callback::new(|_| {}),
            on_toggle_tool: Callback::new(|_| {}),
            on_toggle_skill: Callback::new(|_| {}),
            on_effort_change: Callback::new(|_| {}),
            on_remove_queued: Callback::new(|_| {}),
        }
    }

    pub fn draft(mut self, draft: impl Into<String>) -> Self {
        self.draft = draft.into();
        self
    }

    pub fn placeholder(mut self, placeholder: &'static str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn can_send(mut self, can_send: bool) -> Self {
        self.can_send = can_send;
        self
    }

    pub fn is_busy(mut self, is_busy: bool) -> Self {
        self.is_busy = is_busy;
        self
    }

    pub fn effort(mut self, effort: Effort) -> Self {
        self.effort = effort;
        self
    }

    pub fn refusals(mut self, refusals: u32) -> Self {
        self.refusals = refusals;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_draft_change(mut self, on_draft_change: impl Fn(String) + 'static) -> Self {
        self.on_draft_change = Callback::new(on_draft_change);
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

    pub fn on_toggle_tool(mut self, on_toggle_tool: impl Fn(ToolId) + 'static) -> Self {
        self.on_toggle_tool = Callback::new(on_toggle_tool);
        self
    }

    pub fn on_toggle_skill(mut self, on_toggle_skill: impl Fn(SkillId) + 'static) -> Self {
        self.on_toggle_skill = Callback::new(on_toggle_skill);
        self
    }

    pub fn on_effort_change(mut self, on_effort_change: impl Fn(Effort) + 'static) -> Self {
        self.on_effort_change = Callback::new(on_effort_change);
        self
    }

    pub fn on_remove_queued(mut self, on_remove_queued: impl Fn(usize) + 'static) -> Self {
        self.on_remove_queued = Callback::new(on_remove_queued);
        self
    }
}

impl RenderOnce for Composer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            draft,
            placeholder,
            can_send,
            is_busy,
            attachments,
            tool_ids,
            skill_ids,
            effort,
            queue,
            hint,
            refusals,
            pressed,
            on_draft_change,
            on_send,
            on_attach,
            on_detach,
            on_toggle_tool,
            on_toggle_skill,
            on_effort_change,
            on_remove_queued,
            ..
        } = self;

        let hint_id = use_id(window, cx);
        let file_drop = use_window_file_drop(window, cx, true);
        let picked_count = use_signal(window, cx, || 0_usize);
        let is_mounted = use_signal(window, cx, || false);
        let has_hint = hint != Hint::None;
        let has_queue = !queue.is_empty();
        let chip_count = attachments.len() + tool_ids.len() + skill_ids.len();
        let has_chips = chip_count > 0;
        let attach_press = pressed_quiet_of(pressed == Some("attach"));
        let attach_look = cn([
            Look::new().text_color(theme().muted_foreground),
            attach_press,
        ]);
        let send_press = pressed_solid_of(pressed == Some("send"));
        let send_look = cn([Look::new().ml_auto(), send_press]);
        let shown_value = is_mounted().then_some(draft);

        let send_from_keys = {
            let can_send = can_send.clone();
            let on_send = on_send.clone();
            move |event: KeyDownEvent| {
                if !is_send_key(&event) {
                    return;
                }
                prevent_default();
                if can_send {
                    on_send.call(());
                }
            }
        };
        let attach_picked = move |files: Vec<FileData>| {
            let mut picked = Vec::new();
            for file in &files {
                *picked_count.write() += 1;
                let count = picked_count();
                let attachment = Attachment {
                    id: format!("picked-{count}"),
                    kind: kind_of(file),
                    name: file.name(),
                    bytes: file.size(),
                };
                picked.push(attachment);
            }
            on_attach.call(picked);
        };

        div()
            .look(shell_look())
            .child(AnimatedSize::new().when(has_queue, |parent| {
                parent.child(
                    QueueTray::new(queue).on_remove(move |event| on_remove_queued.call(event)),
                )
            }))
            .child(AnimatedSize::new().when(has_chips, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_wrap().gap_1p5().pb_2())
                        .role(Role::List)
                        .aria_label("Added to this message")
                        .children(attachments.into_iter().map(|attachment| {
                            AttachmentChip::new(attachment.clone())
                                .key(attachment.id.clone())
                                .on_remove({
                                    let on_detach = on_detach.clone();
                                    move |event| on_detach.call(event)
                                })
                        }))
                        .children(tool_ids.iter().copied().map(|id| {
                            ToolChip::new(id).key(format!("{id:?}")).on_remove({
                                let on_toggle_tool = on_toggle_tool.clone();
                                move |event| on_toggle_tool.call(event)
                            })
                        }))
                        .children(skill_ids.iter().copied().map(|id| {
                            SkillChip::new(id).key(format!("{id:?}")).on_remove({
                                let on_toggle_skill = on_toggle_skill.clone();
                                move |event| on_toggle_skill.call(event)
                            })
                        })),
                )
            }))
            .child(
                html::textarea()
                    .look(field_look())
                    .data("composer-field", true)
                    .when_some(shown_value, |parent, text| parent.value(text))
                    .rows(2)
                    .grows_to(FIELD_TALLEST_PX)
                    .aria_label("Message to the agent")
                    .aria_invalid(has_hint)
                    .placeholder(placeholder)
                    .on_input(move |event| on_draft_change.call(event.value()))
                    .on_key_down(send_from_keys)
                    .on_mounted(move |_| is_mounted.set(true)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_1().pt_2())
                    .child(
                        Button::new()
                            .look(attach_look)
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Attach photos or files")
                            .on_click(move |_| file_drop.open_picker())
                            .child(PaperclipIcon::new()),
                    )
                    .child(
                        FileInput::new(file_drop)
                            .multiple(true)
                            .on_change(attach_picked),
                    )
                    .child(
                        ToolsMenu::new(tool_ids.clone(), skill_ids.clone())
                            .is_pressed(pressed == Some("tools"))
                            .on_toggle_tool(move |event| on_toggle_tool.call(event))
                            .on_toggle_skill(move |event| on_toggle_skill.call(event)),
                    )
                    .child(
                        EffortRamp::new()
                            .value(effort)
                            .is_pressed(pressed == Some("effort"))
                            .on_value_change(move |event| on_effort_change.call(event)),
                    )
                    .child(
                        Button::new()
                            .look(send_look)
                            .r#type("button")
                            .size(ButtonSize::Icon)
                            .aria_label(send_label_of(is_busy))
                            .disabled(!can_send)
                            .on_click(move |_| on_send.call(()))
                            .child(Swap::new().swap_key(send_key_of(is_busy)).content(move || {
                                if is_busy {
                                    HourglassIcon::new().into_any_element()
                                } else {
                                    ArrowUpIcon::new().into_any_element()
                                }
                            })),
                    ),
            )
            .when(has_hint, |parent| {
                parent.children([refusals].into_iter().map(|refusal| {
                    HintLine::new(hint)
                        .key(refusal.to_string())
                        .id(hint_id.clone())
                }))
            })
    }
}

pub struct ReadOnlyNote {
    key: Key,
    on_new_session: EventHandler<()>,
}

component!(ReadOnlyNote);
ndekoui_gpui::default_new!(ReadOnlyNote);

#[allow(dead_code)]
impl ReadOnlyNote {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_new_session: Callback::new(|_| {}),
        }
    }

    pub fn on_new_session(mut self, on_new_session: impl Fn(()) + 'static) -> Self {
        self.on_new_session = Callback::new(on_new_session);
        self
    }
}

impl RenderOnce for ReadOnlyNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { on_new_session, .. } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_1p5()
                    .rounded(theme().radius_2xl)
                    .px_3()
                    .py_2()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_w_0()
                            .flex_1(),
                    )
                    .child("This session is read only. Start a new one to write."),
            )
            .child(
                Button::new()
                    .r#type("button")
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| on_new_session.call(()))
                    .child("New session"),
            )
    }
}

fn nudge_script(selector: &str) {
    page::shake(selector);
}
