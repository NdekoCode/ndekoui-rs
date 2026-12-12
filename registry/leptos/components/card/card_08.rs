use leptos::prelude::*;
use ndekoui_leptos::icons::{FileArchiveIcon, FileSpreadsheetIcon, FileTextIcon, ImageIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_region::LiveRegion;

use super::parts::pressed_shape::pressed_shape_of;
use super::parts::use_card_demo::use_card_demo;
use super::parts::use_peek::{use_hover, use_peek};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderFileKind {
    Document,
    Image,
    Sheet,
    Archive,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderFile {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: FolderFileKind,
    /// The size as it reads: "48 KB".
    pub size: &'static str,
}

const FOLDER: &str = "group/folder relative mt-10 block h-28 w-40 shrink-0 cursor-pointer rounded-lg outline-none transition-[scale] duration-150 ease-(--ease-out-strong) active:scale-[0.97] focus-visible:ring-ring focus-visible:ring-offset-background focus-visible:ring-2 focus-visible:ring-offset-4";

const BACK_FILL: &str = "bg-[color-mix(in_oklab,var(--primary)_32%,var(--card))]";

const TAB: &str = "absolute start-0 top-0 h-5 w-16 rounded-t-md";

const BACK: &str = "absolute inset-x-0 top-3 bottom-0 rounded-lg rounded-ss-none";

const SHEET: &str = "bg-card hairline-ring ring-border absolute inset-x-6 bottom-3 flex h-[4.5rem] origin-bottom flex-col gap-1.5 rounded-md p-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-transform duration-300 ease-(--ease-out-strong)";

/// Each sheet rests tucked in the folder and has its own place in the fan.
/// The middle one is drawn last, on top.
const SHEET_POSES: [&str; 3] = [
    "-translate-x-1.5 -translate-y-2 -rotate-3 group-data-[fanned=true]/folder:-translate-x-10 group-data-[fanned=true]/folder:-translate-y-9 group-data-[fanned=true]/folder:-rotate-12",
    "translate-x-1.5 -translate-y-2 rotate-3 delay-[80ms] group-data-[fanned=true]/folder:translate-x-10 group-data-[fanned=true]/folder:-translate-y-9 group-data-[fanned=true]/folder:rotate-12",
    "-translate-y-3 delay-[40ms] group-data-[fanned=true]/folder:-translate-y-12",
];

const FLAP: &str = "hairline-ring ring-primary/30 absolute inset-x-0 bottom-0 flex h-[4.75rem] origin-bottom flex-col items-start justify-end rounded-lg p-3 text-start bg-[color-mix(in_oklab,var(--primary)_14%,var(--card))] transition-transform duration-300 ease-(--ease-out-strong) [transform:perspective(500px)_rotateX(0deg)] group-data-[fanned=true]/folder:[transform:perspective(500px)_rotateX(-24deg)]";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const FOLDER_NAME: &str = "Brand kit";

fn file_count_of(count: usize) -> String {
    if count == 0 {
        return "No files".to_string();
    }
    if count == 1 {
        return "1 file".to_string();
    }
    format!("{count} files")
}

fn kind_icon_of(kind: FolderFileKind) -> AnyView {
    match kind {
        FolderFileKind::Document => view! { <FileTextIcon /> }.into_any(),
        FolderFileKind::Image => view! { <ImageIcon /> }.into_any(),
        FolderFileKind::Sheet => view! { <FileSpreadsheetIcon /> }.into_any(),
        FolderFileKind::Archive => view! { <FileArchiveIcon /> }.into_any(),
    }
}

#[component]
fn Sheet(pose: &'static str) -> impl IntoView {
    let classes = cn(&[SHEET, pose]);
    view! {
        <span aria-hidden="true" class=classes>
            <span class="bg-foreground/10 h-1 w-3/4 rounded-full"></span>
            <span class="bg-foreground/10 h-1 rounded-full"></span>
            <span class="bg-foreground/10 h-1 w-1/2 rounded-full"></span>
        </span>
    }
}

#[component]
fn FileRow(file: FolderFile) -> impl IntoView {
    view! {
        <li class="flex h-9 items-center gap-2.5 px-2 text-[13px]">
            <span class="keycap-3d text-muted-foreground flex size-6 shrink-0 items-center justify-center rounded-md [&_svg]:size-3.5">
                {kind_icon_of(file.kind)}
            </span>
            <span class="min-w-0 flex-1 truncate">{file.name}</span>
            <span class="text-muted-foreground text-xs tabular-nums">{file.size}</span>
        </li>
    }
}

#[component]
fn FileList(files: Vec<FolderFile>) -> impl IntoView {
    if files.is_empty() {
        return view! {
            <p class="text-muted-foreground py-3 text-center text-[13px]">"This folder is empty"</p>
        }
        .into_any();
    }
    let rows = move || {
        files
            .iter()
            .map(|file| view! { <FileRow file=file.clone() /> })
            .collect_view()
    };
    view! { <ul class="bg-foreground/[0.03] flex flex-col rounded-lg p-1">{rows}</ul> }.into_any()
}

/// A folder whose sheets fan out when a person looks closer, and whose
/// list of files folds open under it when it is pressed.
#[component]
fn FolderCard(
    #[prop(into)] name: String,
    files: Vec<FolderFile>,
    /// Whether the list of files shows under the folder.
    #[prop(into)]
    is_open: Signal<bool>,
    #[prop(into)] on_open_change: Callback<bool>,
    /// Fans the files out with no pointer on the folder, for a demonstration.
    #[prop(into, optional)]
    is_fanned: Signal<bool>,
    /// Shows the folder held down, for a demonstration that presses it.
    #[prop(into, optional)]
    is_pressed: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let list_id = use_id();
    let peek = use_peek();
    let is_held_open = move || is_fanned.get() || is_open.get();
    let shows_fan = move || peek.is_peeking() || is_held_open();
    let file_count = file_count_of(files.len());
    let toggle = move |_| {
        let next_is_open = !is_open.get_untracked();
        on_open_change.run(next_is_open);
    };
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["flex w-full flex-col items-center gap-4", &caller_classes])
    };
    let folder_class = move || {
        let pressed_shape = pressed_shape_of(is_pressed.get());
        cn(&[FOLDER, pressed_shape])
    };
    let tab_class = cn(&[TAB, BACK_FILL]);
    let back_class = cn(&[BACK, BACK_FILL]);
    let sheets = move || {
        SHEET_POSES
            .iter()
            .map(|pose| view! { <Sheet pose=*pose /> })
            .collect_view()
    };
    view! {
        <div class=classes>
            <button
                type="button"
                aria-expanded=move || is_open.get().to_string()
                aria-controls=list_id.clone()
                data-fanned=move || shows_fan().to_string()
                on:click=toggle
                on:pointerenter=move |event| peek.hover.starts(&event)
                on:pointerleave=move |_| peek.hover.ends()
                on:focus=move |event| peek.focus_enters(&event)
                on:blur=move |_| peek.focus_leaves()
                class=folder_class
            >
                <span aria-hidden="true" class=tab_class></span>
                <span aria-hidden="true" class=back_class></span>
                {sheets}
                <span class=FLAP>
                    <span class="max-w-full truncate text-[13px] font-medium">{name}</span>
                    <span class="text-foreground/70 text-xs tabular-nums">{file_count}</span>
                </span>
            </button>
            <Fold open=is_open id=list_id class="self-stretch">
                <FileList files=files />
            </Fold>
        </div>
    }
}

fn folder_files() -> Vec<FolderFile> {
    vec![
        FolderFile {
            id: "logo",
            name: "Logo, primary.svg",
            kind: FolderFileKind::Image,
            size: "48 KB",
        },
        FolderFile {
            id: "type",
            name: "Type scale.pdf",
            kind: FolderFileKind::Document,
            size: "1.2 MB",
        },
        FolderFile {
            id: "press",
            name: "Press sheet.xlsx",
            kind: FolderFileKind::Sheet,
            size: "310 KB",
        },
        FolderFile {
            id: "photos",
            name: "Launch photos.zip",
            kind: FolderFileKind::Archive,
            size: "86 MB",
        },
        FolderFile {
            id: "voice",
            name: "Voice and tone.pdf",
            kind: FolderFileKind::Document,
            size: "640 KB",
        },
    ]
}

fn announcement_of(is_open: bool) -> String {
    if is_open {
        let count = folder_files().len();
        let file_count = file_count_of(count);
        return format!("{FOLDER_NAME} open, {file_count}");
    }
    format!("{FOLDER_NAME} closed")
}

/// A folder card: a look closer fans its sheets out, a press folds the
/// list of its files open under it. The demonstration presses it shut,
/// fans it and opens it again.
#[component]
pub fn Card08() -> impl IntoView {
    let is_open = RwSignal::new(true);
    let is_fanned = RwSignal::new(false);
    let announcement = RwSignal::new(String::new());
    let (pressed, press) = use_press::<()>();
    let hover = use_hover();
    let start_over = move || {
        is_open.set(true);
        is_fanned.set(false);
    };
    // Only a person's press is said: a pointer resting on the folder pauses
    // the demonstration, and that pause must stay silent.
    let open_from_folder = Callback::new(move |next_is_open: bool| {
        is_open.set(next_is_open);
        let message = announcement_of(next_is_open);
        announcement.set(message);
    });
    let steps = vec![
        AutoplayStep::new(2400.0, move || press.run(())),
        AutoplayStep::new(PRESS_LEAD, move || is_open.set(false)),
        AutoplayStep::new(1500.0, move || is_fanned.set(true)),
        AutoplayStep::new(1400.0, move || press.run(())),
        AutoplayStep::new(PRESS_LEAD, move || is_open.set(true)),
        AutoplayStep::new(400.0, move || is_fanned.set(false)),
    ];
    let is_enabled = Signal::derive(move || !hover.is_hovered());
    let options = AutoplayOptions::new()
        .loop_after(2000.0)
        .on_reset(start_over)
        .enabled(is_enabled);
    let demo = use_card_demo(steps, options);
    // A pointer on the piece only pauses the demonstration: its fan holds
    // then, and lets go once a person took over.
    let holds_demo_pose = move || demo.is_autoplaying.get() || hover.is_hovered();
    let is_demo_fanned = Signal::derive(move || is_fanned.get() && holds_demo_pose());
    let is_pressed = Signal::derive(move || pressed.get().is_some());
    let message = Signal::derive(move || announcement.get());
    view! {
        <div
            node_ref=demo.node_ref
            class="min-h-[22.25rem] w-full max-w-[20rem]"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <FolderCard
                name=FOLDER_NAME
                files=folder_files()
                is_open=is_open
                on_open_change=open_from_folder
                is_fanned=is_demo_fanned
                is_pressed=is_pressed
            />
            <LiveRegion message=message />
        </div>
    }
}
