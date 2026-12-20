use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{FileTextIcon, ImageIcon, WandIcon, XIcon};

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{Attachment, AttachmentKind, SkillId, ToolId, skill_of, tool_of};

const KILOBYTE: f64 = 1024.0;

const MEGABYTE: f64 = KILOBYTE * KILOBYTE;

const CHIP: &str = "bg-foreground/[0.05] flex h-7 max-w-full items-center gap-1.5 rounded-lg ps-1.5 pe-1 text-xs transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-95 starting:opacity-0";

const REMOVE: &str = "text-muted-foreground hover:bg-foreground/[0.07] hover:text-foreground focus-visible:ring-ring/25 flex size-5 shrink-0 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px] active:scale-[0.97]";

const KIND_ICON: &str = "text-muted-foreground size-3.5 shrink-0";

/// 48 KB, 1.2 MB.
fn format_bytes(bytes: u64) -> String {
    let size = bytes as f64;
    if size < MEGABYTE {
        let kilobytes = size / KILOBYTE;
        let rounded = kilobytes.round();
        let shown = rounded.max(1.0);
        return format!("{shown} KB");
    }
    let megabytes = size / MEGABYTE;
    format!("{megabytes:.1} MB")
}

fn kind_icon_of(kind: AttachmentKind) -> AnyView {
    if kind == AttachmentKind::Photo {
        return view! { <ImageIcon class=KIND_ICON /> }.into_any();
    }
    view! { <FileTextIcon class=KIND_ICON /> }.into_any()
}

/// The cross that takes a chip out of the message.
#[component]
fn RemoveButton(label: String, on_remove: Callback<()>) -> impl IntoView {
    view! {
        <button
            type="button"
            aria-label=label
            on:click=move |_| on_remove.run(())
            class=REMOVE
        >
            <XIcon class="size-3" />
        </button>
    }
}

/// A file of a message, by its name and size. `on_remove` is left out on
/// a message that was already sent: its files can no longer change.
#[component]
pub fn AttachmentChip(
    attachment: Attachment,
    #[prop(optional)] on_remove: Option<Callback<String>>,
) -> impl IntoView {
    let size = format_bytes(attachment.bytes);
    let label = format!("Remove {}", attachment.name);
    let id = attachment.id;
    let remove_button = on_remove.map(|on_remove| {
        let remove = Callback::new(move |()| on_remove.run(id.clone()));
        view! { <RemoveButton label=label on_remove=remove /> }
    });

    view! {
        <li class=CHIP>
            {kind_icon_of(attachment.kind)}
            <span class="min-w-0 truncate">{attachment.name}</span>
            <span class="text-muted-foreground shrink-0 tabular-nums">{size}</span>
            {remove_button}
        </li>
    }
}

/// A tool switched on for the next message.
#[component]
pub fn ToolChip(tool_id: ToolId, on_remove: Callback<ToolId>) -> impl IntoView {
    let tool = tool_of(tool_id);
    let label = format!("Turn off {}", tool.name);
    let remove = Callback::new(move |()| on_remove.run(tool_id));
    let classes = cn(&[CHIP, "ps-1"]);

    view! {
        <li class=classes>
            <BrandTile brand=tool.brand size=BrandTileSize::Sm />
            <span class="min-w-0 truncate">{tool.name}</span>
            <RemoveButton label=label on_remove=remove />
        </li>
    }
}

/// A skill switched on for the next message.
#[component]
pub fn SkillChip(skill_id: SkillId, on_remove: Callback<SkillId>) -> impl IntoView {
    let skill = skill_of(skill_id);
    let label = format!("Turn off {}", skill.name);
    let remove = Callback::new(move |()| on_remove.run(skill_id));
    let classes = cn(&[CHIP, "ps-1"]);

    view! {
        <li class=classes>
            <span
                aria-hidden="true"
                class="keycap-3d text-muted-foreground inline-flex size-4 shrink-0 items-center justify-center rounded-[4px]"
            >
                <WandIcon class="size-2.5" />
            </span>
            <span class="min-w-0 truncate">{skill.name}</span>
            <RemoveButton label=label on_remove=remove />
        </li>
    }
}
