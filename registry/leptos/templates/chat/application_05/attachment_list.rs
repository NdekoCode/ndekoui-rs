use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{FileTextIcon, ImageIcon, XIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

/// The icon of an attachment's kind.
#[component]
fn KindIcon(kind: AttachmentKind) -> impl IntoView {
    match kind {
        AttachmentKind::Document => view! { <FileTextIcon /> }.into_any(),
        AttachmentKind::Image => view! { <ImageIcon /> }.into_any(),
    }
}

/// One attached file, settling in and out.
#[component]
fn AttachmentItem(
    attachment: Attachment,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_remove: Option<Callback<String>>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let Attachment {
        id,
        name,
        size,
        kind,
    } = attachment;
    let plate_style = format!("--gem:{}", gem_of(kind));
    let size_text = format_bytes(size);
    let is_removable = on_remove.is_some();
    let class = cn(&[ITEM, item_end_of(is_removable)]);
    let remove_label = format!("Remove {name}");
    let remove_button = on_remove.map(|on_remove| {
        let remove = move |_| on_remove.run(id.clone());
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=remove_label
                on_click=remove
                class="text-muted-foreground"
            >
                <XIcon class="size-3.5" />
            </Button>
        }
    });
    view! {
        <li class=class style=move || presence.style() node_ref=presence.node()>
            <span aria-hidden="true" style=plate_style class=PLATE>
                <KindIcon kind=kind />
            </span>
            <span class="min-w-0 flex-1">
                <span class="block truncate text-xs font-medium">{name}</span>
                <span class="text-muted-foreground block text-xs tabular-nums">{size_text}</span>
            </span>
            {remove_button}
        </li>
    }
}

/// The files attached to a prompt or a sent message, removable while they
/// are in the composer. The others slide to close the gap a removed one
/// leaves.
#[component]
pub fn AttachmentList(
    #[prop(into)] attachments: Signal<Vec<Attachment>>,
    #[prop(optional)] on_remove: Option<Callback<String>>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || settle_presence_of(should_reduce_motion.get()));
    let slide = use_layout_slide();
    let drawn = RwSignal::new(attachments.get_untracked());
    // Effects run after mount, and never on the server. The items are
    // measured before the page shows the new list, then slide there.
    Effect::new(move |_| {
        let next = attachments.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(LAYOUT_SPRING, reduce);
        drawn.set(next);
    });
    let rows = use_presence_list(
        drawn,
        |attachment: &Attachment| attachment.id.clone(),
        PresenceMode::PopLayout,
    );
    let is_removable = on_remove.is_some();
    let classes = move || {
        let has_attachments = attachments.with(|current| !current.is_empty());
        list_class_of(has_attachments, is_removable, class)
    };
    view! {
        <ul aria-label="Attachments" class=classes node_ref=slide.node()>
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <AttachmentItem
                    attachment=row.item
                    presence=row.presence
                    motion=motion
                    on_remove=on_remove
                />
            </For>
        </ul>
    }
}
