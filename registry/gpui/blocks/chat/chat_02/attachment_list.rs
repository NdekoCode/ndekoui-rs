use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{FileTextIcon, ImageIcon, XIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Attachment, AttachmentKind};
use super::presence::{LAYOUT_SPRING, settle_presence_of};

const KILOBYTE: u64 = 1024;

const MEGABYTE: u64 = KILOBYTE * 1024;

fn list_look() -> Look {
    Look::new().flex().flex_wrap().gap_1p5()
}

fn list_filled_look() -> Look {
    Look::new()
        .flex()
        .flex_wrap()
        .gap_1p5()
        .px_1()
        .pt_1()
        .pb_2()
}

fn item_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .h_11()
        .max_w(rems(15.0))
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .pl_1p5()
        .pr_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn plate_look() -> Look {
    Look::new()
        .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .svg_look(|look| look.size_3p5())
}

pub fn format_bytes(size: u64) -> String {
    if size < KILOBYTE {
        return format!("{size} B");
    }
    let bytes = size as f64;
    if size < MEGABYTE {
        let ratio = bytes / KILOBYTE as f64;
        let kilobytes = ratio.round();
        return format!("{kilobytes} KB");
    }
    let ratio = bytes / MEGABYTE as f64;
    let tenths = (ratio * 10.0).round();
    let megabytes = tenths / 10.0;
    format!("{megabytes} MB")
}

fn gem_of(kind: AttachmentKind) -> &'static str {
    match kind {
        AttachmentKind::Document => "var(--primary)",
        AttachmentKind::Image => "var(--info)",
    }
}

fn list_look_of(has_attachments: bool) -> Look {
    if has_attachments {
        return list_filled_look();
    }
    list_look()
}

fn layout_of(attachments: &[Attachment]) -> String {
    let ids: Vec<&str> = attachments.iter().map(|item| item.id.as_str()).collect();
    ids.join("\n")
}

struct KindIcon {
    key: Key,
    kind: AttachmentKind,
}

component!(KindIcon);

impl KindIcon {
    #[track_caller]
    pub fn new(kind: AttachmentKind) -> Self {
        Self {
            key: Key::here(),
            kind,
        }
    }
}

impl RenderOnce for KindIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { kind, .. } = self;

        match kind {
            AttachmentKind::Document => FileTextIcon::new().into_any_element(),
            AttachmentKind::Image => ImageIcon::new().into_any_element(),
        }
    }
}

struct AttachmentItem {
    key: Key,
    attachment: Attachment,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
    disabled: bool,
}

component!(AttachmentItem);

impl AttachmentItem {
    #[track_caller]
    pub fn new(attachment: Attachment, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            attachment,
            presence,
            motion,
            on_remove: Callback::new(|_| {}),
            disabled: false,
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for AttachmentItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            attachment,
            presence,
            motion,
            on_remove,
            disabled,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let kind = attachment.kind;
        let plate_style = Look::new().var("gem", css_color(gem_of(kind)));
        let size_text = format_bytes(attachment.size);
        let remove_label = format!("Remove {}", attachment.name);
        let removed_id = attachment.id.clone();
        div()
            .look(cn([item_look(), presence.look()]))
            .child(
                div()
                    .look(cn([plate_style, plate_look()]))
                    .data("aria-hidden", true)
                    .child(KindIcon::new(kind)),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .block()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(attachment.name.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .block()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(size_text),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(remove_label)
                    .disabled(disabled)
                    .on_click(move |_| on_remove.call(removed_id.clone()))
                    .child(XIcon::new().look(Look::new().size_3p5())),
            )
            .carried(presence)
    }
}

pub struct AttachmentList {
    key: Key,
    attachments: Vec<Attachment>,
    on_remove: EventHandler<String>,
    disabled: bool,
}

component!(AttachmentList);

#[allow(dead_code)]
impl AttachmentList {
    #[track_caller]
    pub fn new(attachments: Vec<Attachment>) -> Self {
        Self {
            key: Key::here(),
            attachments,
            on_remove: Callback::new(|_| {}),
            disabled: false,
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for AttachmentList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            attachments,
            on_remove,
            disabled,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = settle_presence_of(should_reduce_motion());
        let slide = use_layout_slide(window, cx);
        let layout = layout_of(&attachments);
        slide.follow(&layout, &LAYOUT_SPRING, should_reduce_motion());
        let list = use_presence_list(
            window,
            cx,
            &attachments,
            |attachment: &Attachment| attachment.id.clone(),
            PresenceMode::PopLayout,
        );
        let rows = list.rows();
        let has_attachments = !attachments.is_empty();
        let looks = list_look_of(has_attachments);
        div()
            .look(looks)
            .role(Role::List)
            .aria_label("Attachments")
            .children(rows.into_iter().map(|row| {
                AttachmentItem::new(row.item, row.presence, motion)
                    .key(row.key.clone())
                    .on_remove({
                        let on_remove = on_remove.clone();
                        move |event| on_remove.call(event)
                    })
                    .disabled(disabled)
            }))
    }
}
