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

fn list_padding_look() -> Look {
    Look::new().px_1().pt_1().pb_2()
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
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn item_removable_look() -> Look {
    Look::new().pr_1()
}

fn item_fixed_look() -> Look {
    Look::new().pr_3()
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

fn padding_of(is_padded: bool) -> Look {
    if is_padded {
        return list_padding_look();
    }
    Look::new()
}

fn list_look_of(has_attachments: bool, is_removable: bool, look: Look) -> Look {
    let is_padded = has_attachments && is_removable;
    cn([list_look(), padding_of(is_padded), look])
}

fn item_end_of(is_removable: bool) -> Look {
    if is_removable {
        return item_removable_look();
    }
    item_fixed_look()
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
    on_remove: Option<EventHandler<String>>,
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
            on_remove: None,
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Some(Callback::new(on_remove));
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
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let kind = attachment.kind;
        let plate_style = Look::new().var("gem", css_color(gem_of(kind)));
        let size_text = format_bytes(attachment.size);
        let is_removable = on_remove.is_some();
        let look = cn([item_look(), item_end_of(is_removable)]);
        let remove_label = format!("Remove {}", attachment.name);
        let removed_id = attachment.id.clone();
        div()
            .look(cn([look, presence.look()]))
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
            .when_some(on_remove, |parent, on_remove| {
                parent.child(
                    Button::new()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconSm)
                        .aria_label(remove_label)
                        .on_click(move |_| on_remove.call(removed_id.clone()))
                        .child(XIcon::new().look(Look::new().size_3p5())),
                )
            })
            .carried(presence)
    }
}

pub struct AttachmentList {
    key: Key,
    attachments: Vec<Attachment>,
    on_remove: Option<EventHandler<String>>,
    look: Look,
}

component!(AttachmentList);

#[allow(dead_code)]
impl AttachmentList {
    #[track_caller]
    pub fn new(attachments: Vec<Attachment>) -> Self {
        Self {
            key: Key::here(),
            attachments,
            on_remove: None,
            look: Look::new(),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Some(Callback::new(on_remove));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for AttachmentList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            attachments,
            on_remove,
            look,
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
        let is_removable = on_remove.is_some();
        let looks = list_look_of(has_attachments, is_removable, look);
        div()
            .look(looks)
            .role(Role::List)
            .aria_label("Attachments")
            .children(rows.into_iter().map(|row| {
                AttachmentItem::new(row.item, row.presence, motion)
                    .key(row.key.clone())
                    .when_some(on_remove.clone(), |parent, on_remove| {
                        parent.on_remove(move |event| on_remove.call(event))
                    })
            }))
    }
}
