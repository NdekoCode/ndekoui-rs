use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{FileTextIcon, ImageIcon, XIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Attachment, AttachmentKind};
use super::presence::{LAYOUT_SPRING, settle_presence_of};

const KILOBYTE: u64 = 1024;

const MEGABYTE: u64 = KILOBYTE * 1024;

const LIST: &str = "flex flex-wrap gap-1.5";

const LIST_PADDING: &str = "px-1 pt-1 pb-2";

const ITEM: &str = "bg-card hairline-ring ring-border flex h-11 max-w-60 items-center gap-2 rounded-lg ps-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// Room for the remove button.
const ITEM_REMOVABLE: &str = "pe-1";

const ITEM_FIXED: &str = "pe-3";

const PLATE: &str =
    "gem-plate inline-flex size-7 shrink-0 items-center justify-center rounded-md [&_svg]:size-3.5";

/// A size as the composer writes it: bytes, whole kilobytes, or megabytes
/// to one decimal.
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

fn padding_of(is_padded: bool) -> &'static str {
    if is_padded {
        return LIST_PADDING;
    }
    ""
}

fn list_class_of(has_attachments: bool, is_removable: bool, class: &str) -> String {
    let is_padded = has_attachments && is_removable;
    cn(&[LIST, padding_of(is_padded), class])
}

fn item_end_of(is_removable: bool) -> &'static str {
    if is_removable {
        return ITEM_REMOVABLE;
    }
    ITEM_FIXED
}

/// The order of the attachments, which the slide follows.
fn layout_of(attachments: &[Attachment]) -> String {
    let ids: Vec<&str> = attachments.iter().map(|item| item.id.as_str()).collect();
    ids.join("\n")
}

/// The icon of an attachment's kind.
#[component]
fn KindIcon(kind: AttachmentKind) -> Element {
    match kind {
        AttachmentKind::Document => rsx! {
            FileTextIcon {}
        },
        AttachmentKind::Image => rsx! {
            ImageIcon {}
        },
    }
}

/// One attached file, settling in and out.
#[component]
fn AttachmentItem(
    attachment: Attachment,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: Option<EventHandler<String>>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let kind = attachment.kind;
    let plate_style = format!("--gem:{}", gem_of(kind));
    let size_text = format_bytes(attachment.size);
    let is_removable = on_remove.is_some();
    let class = cn(&[ITEM, item_end_of(is_removable)]);
    let remove_label = format!("Remove {}", attachment.name);
    let removed_id = attachment.id.clone();
    rsx! {
        li {
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            span { aria_hidden: "true", style: plate_style, class: PLATE,
                KindIcon { kind }
            }
            span { class: "min-w-0 flex-1",
                span { class: "block truncate text-xs font-medium", "{attachment.name}" }
                span { class: "text-muted-foreground block text-xs tabular-nums", "{size_text}" }
            }
            if let Some(on_remove) = on_remove {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: remove_label,
                    onclick: move |_| on_remove.call(removed_id.clone()),
                    class: "text-muted-foreground",
                    XIcon { class: "size-3.5" }
                }
            }
        }
    }
}

/// The files attached to a prompt or a sent message, removable while they
/// are in the composer. The others slide to close the gap a removed one
/// leaves.
#[component]
pub fn AttachmentList(
    attachments: Vec<Attachment>,
    on_remove: Option<EventHandler<String>>,
    #[props(default)] class: &'static str,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = settle_presence_of(should_reduce_motion());
    let slide = use_layout_slide();
    let layout = layout_of(&attachments);
    // Measures the items before the list below changes the page.
    slide.follow(&layout, &LAYOUT_SPRING, should_reduce_motion());
    let list = use_presence_list(
        &attachments,
        |attachment: &Attachment| attachment.id.clone(),
        PresenceMode::PopLayout,
    );
    let rows = list.rows();
    let has_attachments = !attachments.is_empty();
    let is_removable = on_remove.is_some();
    let classes = list_class_of(has_attachments, is_removable, class);
    rsx! {
        ul {
            aria_label: "Attachments",
            class: classes,
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            for row in rows {
                AttachmentItem {
                    key: "{row.key}",
                    attachment: row.item,
                    presence: row.presence,
                    motion,
                    on_remove,
                }
            }
        }
    }
}
