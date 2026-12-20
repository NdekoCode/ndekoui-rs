use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FileArchiveIcon, FileSpreadsheetIcon, FileTextIcon, ImageIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::chat_motion::Fold;
use crate::components::live_region::LiveRegion;

use self::parts::pressed_shape::pressed_shape_of;
use self::parts::use_card_demo::use_card_demo;
use self::parts::use_peek::{use_hover, use_peek};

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
const SHEETS: [(&str, &str); 3] = [
    (
        "left",
        "-translate-x-1.5 -translate-y-2 -rotate-3 group-data-[fanned=true]/folder:-translate-x-10 group-data-[fanned=true]/folder:-translate-y-9 group-data-[fanned=true]/folder:-rotate-12",
    ),
    (
        "right",
        "translate-x-1.5 -translate-y-2 rotate-3 delay-[80ms] group-data-[fanned=true]/folder:translate-x-10 group-data-[fanned=true]/folder:-translate-y-9 group-data-[fanned=true]/folder:rotate-12",
    ),
    (
        "middle",
        "-translate-y-3 delay-[40ms] group-data-[fanned=true]/folder:-translate-y-12",
    ),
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

fn kind_icon_of(kind: FolderFileKind) -> Element {
    match kind {
        FolderFileKind::Document => rsx! {
            FileTextIcon {}
        },
        FolderFileKind::Image => rsx! {
            ImageIcon {}
        },
        FolderFileKind::Sheet => rsx! {
            FileSpreadsheetIcon {}
        },
        FolderFileKind::Archive => rsx! {
            FileArchiveIcon {}
        },
    }
}

#[component]
fn Sheet(pose: &'static str) -> Element {
    let classes = cn(&[SHEET, pose]);
    rsx! {
        span { "aria-hidden": "true", class: classes,
            span { class: "bg-foreground/10 h-1 w-3/4 rounded-full" }
            span { class: "bg-foreground/10 h-1 rounded-full" }
            span { class: "bg-foreground/10 h-1 w-1/2 rounded-full" }
        }
    }
}

#[component]
fn FileList(files: Vec<FolderFile>) -> Element {
    if files.is_empty() {
        return rsx! {
            p { class: "text-muted-foreground py-3 text-center text-[13px]", "This folder is empty" }
        };
    }
    rsx! {
        ul { class: "bg-foreground/[0.03] flex flex-col rounded-lg p-1",
            for file in files {
                li {
                    key: "{file.id}",
                    class: "flex h-9 items-center gap-2.5 px-2 text-[13px]",
                    span { class: "keycap-3d text-muted-foreground flex size-6 shrink-0 items-center justify-center rounded-md [&_svg]:size-3.5",
                        {kind_icon_of(file.kind)}
                    }
                    span { class: "min-w-0 flex-1 truncate", "{file.name}" }
                    span { class: "text-muted-foreground text-xs tabular-nums", "{file.size}" }
                }
            }
        }
    }
}

/// A folder whose sheets fan out when a person looks closer, and whose
/// list of files folds open under it when it is pressed.
#[component]
fn FolderCard(
    #[props(into)] name: String,
    files: Vec<FolderFile>,
    /// Whether the list of files shows under the folder.
    is_open: bool,
    on_open_change: EventHandler<bool>,
    /// Fans the files out with no pointer on the folder, for a demonstration.
    #[props(default)]
    is_fanned: bool,
    /// Shows the folder held down, for a demonstration that presses it.
    #[props(default)]
    is_pressed: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let list_id = use_id();
    let peek = use_peek();
    let is_held_open = is_fanned || is_open;
    let shows_fan = peek.is_peeking() || is_held_open;
    let file_count = file_count_of(files.len());
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["flex w-full flex-col items-center gap-4", &caller_classes]);
    let pressed_shape = pressed_shape_of(is_pressed);
    let folder_class = cn(&[FOLDER, pressed_shape]);
    let tab_class = cn(&[TAB, BACK_FILL]);
    let back_class = cn(&[BACK, BACK_FILL]);
    let controls_id = list_id.clone();
    rsx! {
        div { class: classes,
            button {
                r#type: "button",
                "aria-expanded": "{is_open}",
                "aria-controls": controls_id,
                "data-fanned": "{shows_fan}",
                onclick: move |_| on_open_change.call(!is_open),
                onpointerenter: move |event| peek.hover.starts(&event),
                onpointerleave: move |_| peek.hover.ends(),
                onfocus: move |_| peek.focus_enters(),
                onblur: move |_| peek.focus_leaves(),
                class: folder_class,
                span { "aria-hidden": "true", class: tab_class }
                span { "aria-hidden": "true", class: back_class }
                for (id, pose) in SHEETS {
                    Sheet { key: "{id}", pose }
                }
                span { class: FLAP,
                    span { class: "max-w-full truncate text-[13px] font-medium", "{name}" }
                    span { class: "text-foreground/70 text-xs tabular-nums", "{file_count}" }
                }
            }
            Fold { open: is_open, id: list_id, class: "self-stretch",
                FileList { files }
            }
        }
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
pub fn Card08() -> Element {
    let mut is_open = use_signal(|| true);
    let mut is_fanned = use_signal(|| false);
    let mut announcement = use_signal(String::new);
    let (pressed, press) = use_press::<()>();
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let demo = use_card_demo(
        vec![
            AutoplayStep::new(2400.0, move || press.call(())),
            AutoplayStep::new(PRESS_LEAD, move || is_open.set(false)),
            AutoplayStep::new(1500.0, move || is_fanned.set(true)),
            AutoplayStep::new(1400.0, move || press.call(())),
            AutoplayStep::new(PRESS_LEAD, move || is_open.set(true)),
            AutoplayStep::new(400.0, move || is_fanned.set(false)),
        ],
        AutoplayOptions::new()
            .loop_after(2000.0)
            .on_reset(move || {
                is_open.set(true);
                is_fanned.set(false);
            })
            .enabled(!is_hovered),
    );
    // Only a person's press is said: a pointer resting on the folder pauses
    // the demonstration, and that pause must stay silent.
    let open_from_folder = move |next_is_open: bool| {
        is_open.set(next_is_open);
        let message = announcement_of(next_is_open);
        announcement.set(message);
    };
    // A pointer on the piece only pauses the demonstration: its fan holds
    // then, and lets go once a person took over.
    let holds_demo_pose = demo.is_autoplaying() || is_hovered;
    let is_demo_fanned = is_fanned() && holds_demo_pose;
    let is_pressed = pressed().is_some();
    rsx! {
        div {
            class: "min-h-[22.25rem] w-full max-w-[20rem]",
            "data-ndekoui-autoplay": demo.autoplay_mark(),
            "data-ndekoui-kept-height": demo.kept_mark(),
            onmounted: move |event| demo.on_mounted(event),
            onpointerenter: move |event| hover.starts(&event),
            onpointerleave: move |_| hover.ends(),
            FolderCard {
                name: FOLDER_NAME,
                files: folder_files(),
                is_open: is_open(),
                on_open_change: open_from_folder,
                is_fanned: is_demo_fanned,
                is_pressed,
            }
            LiveRegion { message: announcement() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
