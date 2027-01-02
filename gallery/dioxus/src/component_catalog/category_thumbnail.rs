use std::ops::RangeInclusive;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    CheckIcon, ChevronDownIcon, ChevronLeftIcon, ChevronRightIcon, ChevronsUpDownIcon, FolderIcon,
    SearchIcon, UploadIcon, XIcon,
};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::mesh_tile::MeshTile;

const LINE: &str = "block h-1.5 rounded-full bg-foreground/10";

const STRONG_LINE: &str = "block h-1.5 rounded-full bg-foreground/25";

const PRIMARY_PILL: &str = "block h-5 rounded-full bg-primary shadow-[0_1px_2px_rgb(0_0_0/0.14),inset_0_1px_0_rgb(255_255_255/0.12)]";

const OUTLINE_PILL: &str = "block h-5 rounded-full bg-card hairline-ring ring-foreground/15 shadow-[0_1px_2px_rgb(0_0_0/0.05)]";

const FIELD: &str = "flex h-6 items-center gap-1.5 rounded-md bg-card px-2 hairline-ring ring-foreground/15 shadow-[0_1px_2px_rgb(0_0_0/0.05)] text-muted-foreground [&_svg]:size-3";

const RAISED: &str = "surface-raised rounded-lg";

const ICON_CIRCLE: &str = "flex size-5 items-center justify-center rounded-full bg-card hairline-ring ring-foreground/15 text-muted-foreground [&_svg]:size-3";

const MINI_ORB: &str = "block size-4 shrink-0 rounded-full bg-[radial-gradient(circle_at_50%_18%,color-mix(in_oklab,var(--orb)_62%,white),var(--orb)_58%,color-mix(in_oklab,var(--orb)_82%,black))] shadow-[0_0_0_2px_var(--popover),0_1px_3px_color-mix(in_oklab,var(--orb)_45%,transparent)]";

const AVATAR_DOT: &str = "keycap-3d block size-4 shrink-0 rounded-full";

#[component]
fn Line(class: &'static str) -> Element {
    rsx! {
        span { class: cn(&[LINE, class]) }
    }
}

#[component]
fn StrongLine(class: &'static str) -> Element {
    rsx! {
        span { class: cn(&[STRONG_LINE, class]) }
    }
}

#[component]
fn Orb(color: &'static str) -> Element {
    let orb_style = format!("--orb:{color}");
    rsx! {
        span { class: MINI_ORB, style: orb_style }
    }
}

#[component]
fn MiniChip(color: &'static str, class: &'static str) -> Element {
    let chip_style = format!("--chip:{color}");
    rsx! {
        span { class: cn(&["chip-3d block h-3.5 rounded-[4px]", class]), style: chip_style }
    }
}

#[component]
fn MiniCheck(checked: bool) -> Element {
    if checked {
        return rsx! {
            span { class: "bg-primary text-primary-foreground flex size-3.5 items-center justify-center rounded-[4px] [&_svg]:size-2.5",
                CheckIcon { stroke_width: 3.0 }
            }
        };
    }
    rsx! {
        span { class: "bg-card hairline-ring ring-foreground/25 block size-3.5 rounded-[4px]" }
    }
}

fn series_style(series: u8) -> String {
    format!("--chip:var(--series-{series})")
}

fn series_fill(series: u8) -> String {
    format!("background-color:var(--series-{series})")
}

#[component]
fn SeriesDot(series: u8) -> Element {
    rsx! {
        span { class: "chip-3d block size-2.5 shrink-0 rounded-full", style: series_style(series) }
    }
}

#[component]
fn CitationMark(label: &'static str) -> Element {
    rsx! {
        span { class: "bg-primary/15 text-primary-ink flex h-3 min-w-3 items-center justify-center rounded-[3px] px-0.5 text-[7px] font-semibold",
            "{label}"
        }
    }
}

#[component]
fn RunMark(is_running: bool) -> Element {
    if is_running {
        return rsx! {
            span { class: "border-foreground/20 border-t-primary block size-3 shrink-0 rounded-full border-[1.5px]" }
        };
    }
    rsx! {
        Orb { color: "var(--success)" }
    }
}

fn button_thumb() -> Element {
    rsx! {
        div { class: "flex items-center gap-2",
            span { class: cn(&[PRIMARY_PILL, "w-16"]) }
            span { class: cn(&[OUTLINE_PILL, "w-14"]) }
            span { class: ICON_CIRCLE,
                SearchIcon {}
            }
        }
    }
}

fn dropdown_thumb() -> Element {
    rsx! {
        div { class: "flex flex-col items-start gap-1.5",
            span { class: cn(&[OUTLINE_PILL, "w-16"]) }
            div { class: cn(&[RAISED, "flex w-32 flex-col gap-1 p-1"]),
                div { class: "bg-foreground/5 flex h-4 items-center gap-1.5 rounded-[4px] px-1.5",
                    Line { class: "w-14" }
                    span { class: "chip-3d ms-auto block size-2.5 rounded-full [--chip:var(--primary)]" }
                }
                div { class: "flex h-4 items-center px-1.5",
                    Line { class: "w-16" }
                }
                div { class: "flex h-4 items-center px-1.5",
                    span { class: "bg-destructive/30 block h-1.5 w-12 rounded-full" }
                }
            }
        }
    }
}

fn input_thumb() -> Element {
    rsx! {
        div { class: "flex w-36 flex-col gap-1.5",
            StrongLine { class: "w-10" }
            div { class: FIELD,
                SearchIcon {}
                Line { class: "w-16" }
            }
            Line { class: "w-24" }
        }
    }
}

fn textarea_thumb() -> Element {
    rsx! {
        div { class: "flex w-36 flex-col gap-1.5",
            div { class: cn(&[FIELD, "h-14 flex-col items-start gap-1.5 py-2"]),
                Line { class: "w-24" }
                Line { class: "w-20" }
                Line { class: "w-12" }
            }
            span { class: "text-muted-foreground self-end text-[8px] tabular-nums",
                "42/180"
            }
        }
    }
}

fn select_thumb() -> Element {
    rsx! {
        div { class: "flex w-32 flex-col gap-1.5",
            div { class: FIELD,
                StrongLine { class: "w-14" }
                ChevronsUpDownIcon { class: "ms-auto" }
            }
            div { class: cn(&[RAISED, "flex flex-col gap-1 p-1"]),
                div { class: "flex h-4 items-center px-1.5",
                    Line { class: "w-12" }
                }
                div { class: "bg-foreground/5 flex h-4 items-center rounded-[4px] px-1.5",
                    Line { class: "w-16" }
                }
            }
        }
    }
}

fn checkbox_thumb() -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex items-center gap-2",
                MiniCheck { checked: true }
                Line { class: "w-20" }
            }
            div { class: "flex items-center gap-2",
                MiniCheck { checked: true }
                Line { class: "w-16" }
            }
            div { class: "flex items-center gap-2",
                MiniCheck { checked: false }
                Line { class: "w-24" }
            }
        }
    }
}

fn radio_thumb() -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex items-center gap-2",
                span { class: "bg-primary flex size-3.5 items-center justify-center rounded-full",
                    span { class: "block size-1.5 rounded-full bg-white" }
                }
                Line { class: "w-20" }
            }
            div { class: "flex items-center gap-2",
                span { class: "bg-card hairline-ring ring-foreground/25 block size-3.5 rounded-full" }
                Line { class: "w-16" }
            }
            div { class: "flex items-center gap-2",
                span { class: "bg-card hairline-ring ring-foreground/25 block size-3.5 rounded-full" }
                Line { class: "w-24" }
            }
        }
    }
}

fn switch_thumb() -> Element {
    rsx! {
        div { class: "flex flex-col gap-2.5",
            div { class: "flex items-center gap-2",
                span { class: "bg-primary flex h-4 w-7 items-center justify-end rounded-full p-0.5",
                    span { class: "block size-3 rounded-full bg-white shadow-sm" }
                }
                Line { class: "w-16" }
            }
            div { class: "flex items-center gap-2",
                span { class: "bg-foreground/15 flex h-4 w-7 items-center rounded-full p-0.5",
                    span { class: "block size-3 rounded-full bg-white shadow-sm" }
                }
                Line { class: "w-20" }
            }
        }
    }
}

fn slider_thumb() -> Element {
    rsx! {
        div { class: "flex w-36 items-center gap-2",
            div { class: "bg-foreground/10 relative h-1 flex-1 rounded-full",
                span { class: "bg-primary absolute inset-y-0 left-0 w-3/5 rounded-full" }
                span { class: "hairline-ring ring-foreground/15 absolute top-1/2 left-3/5 block size-3.5 -translate-x-1/2 -translate-y-1/2 rounded-full bg-white shadow-[0_1px_3px_rgb(0_0_0/0.18)]" }
            }
            span { class: "keycap-3d text-muted-foreground flex h-4 items-center rounded-[4px] px-1 text-[8px] font-medium tabular-nums",
                "60"
            }
        }
    }
}

const CALENDAR_DAYS: RangeInclusive<u8> = 1..=28;

fn calendar_day_class(day: u8) -> &'static str {
    let is_picked = day == 12;
    let is_after_picked = day > 12;
    let is_before_end = day < 17;
    let is_in_range = is_after_picked && is_before_end;
    if is_picked {
        return "bg-primary";
    }
    if is_in_range {
        return "bg-primary/15";
    }
    "bg-foreground/[0.07]"
}

fn day_view(day: u8) -> Element {
    rsx! {
        span { class: cn(&["block size-2.5 rounded-[3px]", calendar_day_class(day)]) }
    }
}

fn date_picker_thumb() -> Element {
    rsx! {
        div { class: cn(&[RAISED, "flex flex-col gap-1.5 p-2"]),
            div { class: "text-muted-foreground flex items-center justify-between [&_svg]:size-2.5",
                ChevronLeftIcon {}
                StrongLine { class: "w-10" }
                ChevronRightIcon {}
            }
            div { class: "grid grid-cols-7 gap-1",
                for item in CALENDAR_DAYS { {day_view(item)} }
            }
        }
    }
}

fn file_upload_thumb() -> Element {
    rsx! {
        div { class: "hairline-border border-foreground/25 flex h-20 w-36 flex-col items-center justify-center gap-1.5 rounded-lg border-dashed",
            span { class: ICON_CIRCLE,
                UploadIcon {}
            }
            Line { class: "w-16" }
        }
    }
}

fn image_cropper_thumb() -> Element {
    rsx! {
        div { class: "bg-primary/15 relative h-20 w-32 overflow-hidden rounded-lg",
            span { class: "bg-warning/60 absolute top-3 right-5 size-4 rounded-full" }
            span { class: "bg-primary/45 absolute -bottom-6 -left-4 h-14 w-24 rounded-[50%]" }
            span { class: "bg-primary/30 absolute -right-6 -bottom-8 h-14 w-24 rounded-[50%]" }
            span { class: "absolute inset-x-7 inset-y-3 rounded-[3px] border-2 border-white shadow-[0_0_0_999px_rgb(0_0_0/0.3)]" }
        }
    }
}

fn dialog_thumb() -> Element {
    rsx! {
        div { class: "bg-foreground/[0.06] flex h-24 w-40 items-center justify-center rounded-lg",
            div { class: cn(&[RAISED, "flex w-28 flex-col gap-1.5 rounded-xl p-2.5"]),
                StrongLine { class: "w-14" }
                Line { class: "w-20" }
                div { class: "mt-1 flex justify-end gap-1",
                    span { class: cn(&[OUTLINE_PILL, "h-3.5 w-8"]) }
                    span { class: cn(&[PRIMARY_PILL, "h-3.5 w-9"]) }
                }
            }
        }
    }
}

fn popover_thumb() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-1.5",
            div { class: cn(&[RAISED, "flex w-28 flex-col gap-1.5 rounded-xl p-2.5"]),
                StrongLine { class: "w-12" }
                Line { class: "w-20" }
                div { class: cn(&[FIELD, "h-4"]),
                    Line { class: "w-10" }
                }
            }
            span { class: cn(&[OUTLINE_PILL, "w-14"]) }
        }
    }
}

fn tooltip_thumb() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-1.5",
            span { class: "from-popover hairline-ring ring-border flex h-5 items-center rounded-md bg-linear-to-b to-[color-mix(in_oklab,var(--popover),var(--primary)_9%)] px-2 shadow-md shadow-black/6",
                Line { class: "w-14" }
            }
            span { class: ICON_CIRCLE,
                SearchIcon {}
            }
        }
    }
}

fn navbar_thumb() -> Element {
    rsx! {
        div { class: "bg-card hairline-ring ring-border flex w-44 items-center gap-2 rounded-lg px-2 py-1.5",
            span { class: "gem-plate block size-3.5 rounded-[4px] [--gem:var(--primary)]" }
            span { class: "bg-foreground/5 flex h-3.5 items-center rounded-[4px] px-1",
                Line { class: "w-6" }
            }
            Line { class: "w-6" }
            Line { class: "w-6" }
            span { class: cn(&[PRIMARY_PILL, "ms-auto h-3.5 w-9"]) }
        }
    }
}

fn breadcrumb_thumb() -> Element {
    rsx! {
        div { class: "text-muted-foreground/60 flex items-center gap-1.5 [&_svg]:size-2.5",
            Line { class: "w-8" }
            ChevronRightIcon {}
            Line { class: "w-10" }
            ChevronRightIcon {}
            StrongLine { class: "w-12" }
        }
    }
}

fn pagination_thumb() -> Element {
    rsx! {
        div { class: "text-muted-foreground flex items-center gap-1 text-[8px] font-medium tabular-nums",
            span { class: "flex size-5 items-center justify-center [&_svg]:size-3",
                ChevronLeftIcon {}
            }
            span { class: "flex size-5 items-center justify-center",
                "1"
            }
            span { class: "bg-card text-foreground hairline-ring ring-foreground/15 flex size-5 items-center justify-center rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.05)]",
                "2"
            }
            span { class: "flex size-5 items-center justify-center",
                "3"
            }
            span { class: "flex size-5 items-center justify-center [&_svg]:size-3",
                ChevronRightIcon {}
            }
        }
    }
}

fn tabs_thumb() -> Element {
    rsx! {
        div { class: "flex flex-col items-start gap-3",
            div { class: "bg-foreground/[0.05] flex items-center gap-0.5 rounded-md p-0.5",
                span { class: "bg-card hairline-ring ring-foreground/10 flex h-4 w-10 items-center justify-center rounded-[4px] shadow-[0_1px_2px_rgb(0_0_0/0.08)]",
                    StrongLine { class: "w-6" }
                }
                span { class: "flex h-4 w-10 items-center justify-center",
                    Line { class: "w-6" }
                }
                span { class: "flex h-4 w-10 items-center justify-center",
                    Line { class: "w-6" }
                }
            }
            div { class: "relative flex gap-3 pb-1.5",
                StrongLine { class: "w-8" }
                Line { class: "w-8" }
                Line { class: "w-8" }
                span { class: "bg-primary absolute bottom-0 left-0 block h-0.5 w-8 rounded-full" }
            }
        }
    }
}

fn stepper_thumb() -> Element {
    rsx! {
        div { class: "flex w-40 items-center",
            span { class: "bg-primary text-primary-foreground flex size-4 items-center justify-center rounded-full [&_svg]:size-2.5",
                CheckIcon { stroke_width: 3.0 }
            }
            span { class: "bg-primary mx-1 block h-0.5 flex-1 rounded-full" }
            span { class: "bg-primary text-primary-foreground flex size-4 items-center justify-center rounded-full text-[8px] font-medium",
                "2"
            }
            span { class: "bg-foreground/10 mx-1 block h-0.5 flex-1 rounded-full" }
            span { class: "bg-foreground/[0.07] text-muted-foreground flex size-4 items-center justify-center rounded-full text-[8px] font-medium",
                "3"
            }
        }
    }
}

const TABLE_STATUSES: [&str; 4] = [
    "var(--success)",
    "var(--warning)",
    "var(--info)",
    "var(--success)",
];

fn table_row(color: &'static str) -> Element {
    rsx! {
        div { class: "flex h-4 items-center gap-2",
            Line { class: "w-14" }
            MiniChip { color: color, class: "ms-auto w-7" }
        }
    }
}

fn table_thumb() -> Element {
    rsx! {
        div { class: "bg-card hairline-ring ring-border hairline-divide-y divide-border flex w-44 flex-col rounded-lg px-2 py-1",
            div { class: "flex h-4 items-center gap-2",
                Line { class: "bg-foreground/15 w-10" }
                Line { class: "bg-foreground/15 ms-auto w-6" }
            }
            for item in TABLE_STATUSES { {table_row(item)} }
        }
    }
}

fn tree_thumb() -> Element {
    rsx! {
        div { class: "text-muted-foreground flex flex-col gap-1.5 [&_svg]:size-3",
            div { class: "flex items-center gap-1",
                ChevronDownIcon {}
                FolderIcon {}
                StrongLine { class: "w-14" }
            }
            div { class: "flex items-center gap-1 ps-4",
                ChevronDownIcon {}
                FolderIcon {}
                Line { class: "w-12" }
            }
            div { class: "bg-primary/[0.08] flex items-center gap-1 rounded-[4px] py-0.5 ps-11 pe-1",
                Line { class: "w-12" }
            }
            div { class: "flex items-center gap-1 ps-11",
                Line { class: "w-16" }
            }
        }
    }
}

const TIMELINE_STEPS: [(&str, &str); 3] = [
    ("w-20", "border-primary"),
    ("w-16", "border-primary"),
    ("w-24", "border-primary/25"),
];

fn timeline_step((width, border): (&'static str, &'static str)) -> Element {
    rsx! {
        div { class: "relative flex flex-col gap-1",
            span { class: cn(&["bg-card absolute top-0 -left-[18px] block size-2.5 rounded-full border-2", border]) }
            StrongLine { class: "w-10" }
            Line { class: width }
        }
    }
}

fn timeline_thumb() -> Element {
    rsx! {
        div { class: "relative flex flex-col gap-3 ps-5",
            span { class: "bg-primary/15 absolute top-1 bottom-1 left-1.5 block w-0.5 rounded-full" }
            span { class: "bg-primary absolute top-1 left-1.5 block h-6 w-0.5 rounded-full" }
            for item in TIMELINE_STEPS { {timeline_step(item)} }
        }
    }
}

fn accordion_thumb() -> Element {
    rsx! {
        div { class: "hairline-divide-y divide-border text-muted-foreground flex w-40 flex-col [&_svg]:size-3",
            div { class: "flex h-5 items-center",
                StrongLine { class: "w-20" }
                ChevronDownIcon { class: "ms-auto" }
            }
            div { class: "flex flex-col gap-1 py-1.5",
                div { class: "flex items-center",
                    StrongLine { class: "w-24" }
                    ChevronDownIcon { class: "ms-auto rotate-180" }
                }
                Line { class: "w-32" }
                Line { class: "w-20" }
            }
            div { class: "flex h-5 items-center",
                StrongLine { class: "w-16" }
                ChevronDownIcon { class: "ms-auto" }
            }
        }
    }
}

const AVATAR_TINTS: [&str; 3] = [
    "bg-[color-mix(in_oklab,var(--primary)_25%,var(--muted))]",
    "bg-[color-mix(in_oklab,var(--success)_25%,var(--muted))]",
    "bg-[color-mix(in_oklab,var(--warning)_30%,var(--muted))]",
];

fn avatar_view(tint: &'static str) -> Element {
    rsx! {
        span { class: cn(&["ring-card block size-7 rounded-full ring-2", tint]) }
    }
}

fn avatar_thumb() -> Element {
    rsx! {
        div { class: "flex -space-x-1.5",
            for item in AVATAR_TINTS { {avatar_view(item)} }
            span { class: "bg-muted text-muted-foreground ring-card flex size-7 items-center justify-center rounded-full text-[8px] font-medium ring-2",
                "+3"
            }
        }
    }
}

fn badge_thumb() -> Element {
    rsx! {
        div { class: "grid grid-cols-3 gap-1.5",
            MiniChip { color: "var(--primary)", class: "w-9" }
            MiniChip { color: "var(--success)", class: "w-9" }
            MiniChip { color: "var(--warning)", class: "w-9" }
            MiniChip { color: "var(--info)", class: "w-9" }
            MiniChip { color: "var(--destructive)", class: "w-9" }
            MiniChip { color: "var(--muted-foreground)", class: "w-9" }
        }
    }
}

fn event_calendar_thumb() -> Element {
    rsx! {
        div { class: "bg-card hairline-ring ring-border grid w-44 grid-cols-5 gap-1 rounded-lg p-1.5",
            MiniChip { color: "var(--primary)", class: "col-span-2 h-4" }
            span {}
            MiniChip { color: "var(--success)", class: "col-span-2 h-4" }
            span {}
            MiniChip { color: "var(--warning)", class: "col-span-3 h-4" }
            span {}
            MiniChip { color: "var(--info)", class: "h-4" }
            span {}
            span {}
            MiniChip { color: "var(--primary)", class: "col-span-2 h-4" }
        }
    }
}

fn alert_thumb() -> Element {
    rsx! {
        div { class: "bg-card hairline-ring ring-border flex w-40 items-center gap-2 rounded-lg p-2",
            Orb { color: "var(--success)" }
            div { class: "flex flex-1 flex-col gap-1",
                StrongLine { class: "w-14" }
                Line { class: "w-20" }
            }
        }
    }
}

fn banner_thumb() -> Element {
    rsx! {
        div { class: "surface-brand text-muted-foreground flex w-44 items-center gap-2 rounded-lg px-2 py-1.5 [&_svg]:size-2.5",
            StrongLine { class: "w-20" }
            span { class: cn(&[PRIMARY_PILL, "ms-auto h-3.5 w-9"]) }
            XIcon {}
        }
    }
}

fn notification_thumb() -> Element {
    rsx! {
        div { class: "relative h-16 w-40",
            div { class: cn(&[RAISED, "absolute inset-x-3 top-0 h-10 rounded-xl opacity-60"]) }
            div { class: cn(&[RAISED, "absolute inset-x-0 top-3 flex items-center gap-2 rounded-xl p-2"]),
                Orb { color: "var(--info)" }
                div { class: "flex flex-1 flex-col gap-1",
                    StrongLine { class: "w-14" }
                    Line { class: "w-20" }
                }
            }
        }
    }
}

fn activity_thumb() -> Element {
    rsx! {
        div { class: "flex w-44 flex-col gap-2.5",
            div { class: "flex items-center gap-2",
                span { class: AVATAR_DOT }
                StrongLine { class: "w-10" }
                Line { class: "w-16" }
            }
            div { class: "flex items-center gap-2",
                span { class: AVATAR_DOT }
                span { class: "bg-foreground/10 block h-3.5 w-9 rounded-[4px]" }
                ChevronRightIcon { class: "text-muted-foreground size-2.5" }
                MiniChip { color: "var(--primary)", class: "w-9" }
            }
            div { class: "flex items-center gap-2",
                span { class: AVATAR_DOT }
                StrongLine { class: "w-12" }
                Line { class: "w-12" }
            }
        }
    }
}

fn subtask_thumb() -> Element {
    rsx! {
        div { class: "flex w-40 flex-col gap-2.5",
            div { class: "flex items-center gap-2",
                span { class: "border-primary border-e-foreground/15 border-b-foreground/15 block size-4 rounded-full border-2" }
                StrongLine { class: "w-8" }
            }
            div { class: "flex flex-col gap-2",
                div { class: "flex items-center gap-2",
                    MiniCheck { checked: true }
                    span { class: "bg-foreground/25 block h-px w-20" }
                }
                div { class: "flex items-center gap-2",
                    MiniCheck { checked: true }
                    span { class: "bg-foreground/25 block h-px w-16" }
                }
                div { class: "flex items-center gap-2",
                    MiniCheck { checked: false }
                    Line { class: "w-24" }
                }
                div { class: "flex items-center gap-2",
                    MiniCheck { checked: false }
                    Line { class: "w-14" }
                }
            }
        }
    }
}

fn comment_thumb() -> Element {
    rsx! {
        div { class: "flex w-44 flex-col gap-2",
            div { class: "flex gap-2",
                span { class: AVATAR_DOT }
                div { class: "flex flex-1 flex-col gap-1.5",
                    StrongLine { class: "w-14" }
                    div { class: "flex items-center gap-1",
                        Line { class: "w-8" }
                        span { class: "bg-primary/15 block h-2.5 w-9 rounded-[3px]" }
                        Line { class: "w-10" }
                    }
                    div { class: "flex items-center gap-1",
                        span { class: "bg-primary/15 ring-primary/30 block h-3.5 w-7 rounded-full ring-1" }
                        span { class: cn(&[OUTLINE_PILL, "h-3.5 w-5"]) }
                    }
                }
            }
            div { class: "ms-6 flex items-center gap-2",
                span { class: "keycap-3d block size-3 shrink-0 rounded-full" }
                Line { class: "w-20" }
            }
        }
    }
}

fn teams_thumb() -> Element {
    rsx! {
        div { class: "flex w-44 flex-col gap-3",
            div { class: "flex items-center gap-2",
                MeshTile { seed: "Design system", color: "var(--primary)", class: "size-6 rounded-md" }
                div { class: "flex flex-col gap-1",
                    StrongLine { class: "w-16" }
                    Line { class: "w-10" }
                }
            }
            div { class: "flex items-center",
                span { class: "keycap-3d ring-card block size-5 rounded-full ring-2" }
                span { class: "keycap-3d ring-card relative -ms-1.5 block size-5 rounded-full ring-2",
                    span { class: "chip-3d ring-card absolute -end-0.5 -bottom-0.5 block size-2 rounded-full ring-1", style: "--chip:var(--success)" }
                }
                span { class: "keycap-3d ring-card -ms-1.5 block size-5 rounded-full ring-2" }
                Line { class: "ms-2 w-8" }
            }
        }
    }
}

fn modal_thumb() -> Element {
    rsx! {
        div { class: cn(&[RAISED, "flex w-44 flex-col gap-2.5 rounded-xl p-2.5"]),
            StrongLine { class: "w-16" }
            div { class: "flex items-center gap-1.5",
                div { class: cn(&[FIELD, "flex-1 gap-1"]),
                    MiniChip { color: "var(--primary)", class: "w-6" }
                    MiniChip { color: "var(--warning)", class: "w-6" }
                    MiniChip { color: "var(--info)", class: "w-5" }
                }
                span { class: cn(&[PRIMARY_PILL, "w-9"]) }
            }
            div { class: "flex items-center gap-2",
                span { class: "keycap-3d block size-4 rounded-full" }
                Line { class: "w-16" }
            }
            div { class: "flex items-center gap-2",
                span { class: "border-foreground/25 block size-4 rounded-full border border-dashed" }
                Line { class: "w-12" }
            }
        }
    }
}

fn aside_thumb() -> Element {
    rsx! {
        div { class: "bg-card hairline-ring ring-foreground/10 relative flex h-24 w-44 overflow-hidden rounded-lg",
            div { class: "flex flex-1 flex-col gap-1.5 p-2",
                Line { class: "w-14" }
                Line { class: "w-10" }
                Line { class: "w-12" }
            }
            div { class: cn(&[RAISED, "my-1 me-1 flex w-24 flex-col gap-2 rounded-md p-2"]),
                StrongLine { class: "w-14" }
                div { class: "flex items-center justify-between",
                    Line { class: "w-6" }
                    Line { class: "w-8" }
                }
                div { class: "flex items-center justify-between",
                    Line { class: "w-7" }
                    MiniChip { color: "var(--primary)", class: "w-8" }
                }
                div { class: "flex items-center justify-between",
                    Line { class: "w-5" }
                    Line { class: "w-9" }
                }
            }
        }
    }
}

fn prompt_thumb() -> Element {
    rsx! {
        div { class: "bg-card hairline-ring ring-foreground/12 flex w-44 flex-col gap-3 rounded-xl p-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.05)]",
            div { class: "flex flex-col gap-1.5",
                StrongLine { class: "w-28" }
                Line { class: "w-20" }
            }
            div { class: "flex items-center gap-1.5",
                span { class: cn(&[OUTLINE_PILL, "h-4 w-12"]) }
                span { class: cn(&[OUTLINE_PILL, "h-4 w-8"]) }
                span { class: "bg-foreground ms-auto block size-5 rounded-full" }
            }
        }
    }
}

fn answer_thumb() -> Element {
    rsx! {
        div { class: "flex w-44 flex-col gap-2",
            div { class: "flex items-center gap-1",
                Line { class: "w-24" }
                CitationMark { label: "1" }
            }
            div { class: "flex items-center gap-1",
                Line { class: "w-16" }
                CitationMark { label: "2" }
                Line { class: "w-10" }
            }
            Line { class: "w-28" }
            div { class: "mt-1 flex items-center gap-1.5",
                span { class: cn(&[OUTLINE_PILL, "h-4 w-14"]) }
                span { class: cn(&[OUTLINE_PILL, "h-4 w-12"]) }
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Lane {
    series: u8,
    start: &'static str,
    width: &'static str,
}

const LANES: [Lane; 3] = [
    Lane {
        series: 1,
        start: "ms-0",
        width: "w-20",
    },
    Lane {
        series: 2,
        start: "ms-6",
        width: "w-16",
    },
    Lane {
        series: 3,
        start: "ms-3",
        width: "w-24",
    },
];

fn lane_row(lane: Lane) -> Element {
    rsx! {
        div { class: "flex items-center gap-2",
            SeriesDot { series: lane.series }
            div { class: "bg-foreground/[0.05] flex h-3 flex-1 items-center rounded-full",
                span { class: cn(&["block h-3 rounded-full opacity-80", lane.start, lane.width]), style: series_fill(lane.series) }
            }
        }
    }
}

fn agent_thumb() -> Element {
    rsx! {
        div { class: "flex w-44 flex-col gap-2.5",
            for item in LANES { {lane_row(item)} }
        }
    }
}

#[derive(Clone, Copy)]
struct RunRow {
    is_running: bool,
    width: &'static str,
}

const RUN_ROWS: [RunRow; 3] = [
    RunRow {
        is_running: false,
        width: "w-20",
    },
    RunRow {
        is_running: false,
        width: "w-16",
    },
    RunRow {
        is_running: true,
        width: "w-24",
    },
];

fn run_row(row: RunRow) -> Element {
    rsx! {
        div { class: "flex items-center gap-2",
            RunMark { is_running: row.is_running }
            Line { class: row.width }
            span { class: "text-muted-foreground ms-auto text-[8px] tabular-nums",
                "1.2s"
            }
        }
    }
}

fn run_thumb() -> Element {
    rsx! {
        div { class: "flex w-44 flex-col gap-2",
            for item in RUN_ROWS { {run_row(item)} }
        }
    }
}

fn review_thumb() -> Element {
    rsx! {
        div { class: cn(&[RAISED, "flex w-44 flex-col gap-2.5 rounded-xl p-2.5"]),
            div { class: "bg-foreground/[0.04] flex h-5 items-center rounded-md px-1.5",
                span { class: "text-muted-foreground font-mono text-[7px]",
                    "rm -rf ./cache"
                }
            }
            div { class: "flex items-center gap-1.5",
                MiniChip { color: "var(--warning)", class: "w-8" }
                span { class: cn(&[OUTLINE_PILL, "ms-auto h-4 w-9"]) }
                span { class: cn(&[PRIMARY_PILL, "h-4 w-10"]) }
            }
        }
    }
}

const VOICE_BARS: [&str; 7] = ["h-2", "h-4", "h-6", "h-3", "h-5", "h-2", "h-4"];

fn voice_bar(height: &'static str) -> Element {
    rsx! {
        span { class: cn(&["bg-foreground/30 block w-1 rounded-full", height]) }
    }
}

fn voice_thumb() -> Element {
    rsx! {
        div { class: "flex items-center gap-4",
            span { class: "bg-card hairline-ring ring-foreground/15 flex size-12 items-center justify-center rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.05)]",
                span { class: "bg-primary/80 block size-6 rounded-full" }
            }
            div { class: "flex items-center gap-0.5",
                for item in VOICE_BARS { {voice_bar(item)} }
            }
        }
    }
}

fn card_thumb() -> Element {
    rsx! {
        div { class: "relative h-20 w-36",
            span { class: "bg-card hairline-ring ring-foreground/10 absolute inset-x-6 top-0 block h-14 rounded-lg" }
            span { class: "bg-card hairline-ring ring-foreground/12 absolute inset-x-3 top-2 block h-14 rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.05)]" }
            span { class: "bg-card hairline-ring ring-foreground/12 absolute inset-x-0 top-4 flex h-14 items-center gap-2 rounded-lg px-3 shadow-[0_1px_2px_rgb(0_0_0/0.05)]",
                Avatar { seed: "Ines Laurent", class: "size-7" }
                span { class: "flex flex-col gap-1.5",
                    StrongLine { class: "w-14" }
                    Line { class: "w-9" }
                }
            }
        }
    }
}

const CHART_BARS: [&str; 7] = ["h-5", "h-8", "h-6", "h-10", "h-7", "h-12", "h-9"];

fn chart_bar(height: &'static str) -> Element {
    rsx! {
        span { class: cn(&["bg-primary/80 block flex-1 rounded-t-[3px]", height]) }
    }
}

fn chart_thumb() -> Element {
    rsx! {
        div { class: "relative flex h-16 w-44 items-end gap-1.5",
            for item in CHART_BARS { {chart_bar(item)} }
            span { class: "border-foreground/30 absolute inset-x-0 bottom-7 border-t border-dashed" }
        }
    }
}

fn background_thumb() -> Element {
    rsx! {
        div { class: "relative h-20 w-44 overflow-hidden rounded-lg [mask-image:radial-gradient(ellipse_at_center,black,transparent_75%)]",
            div { class: "absolute inset-0 bg-[linear-gradient(to_right,var(--border)_1px,transparent_1px),linear-gradient(to_bottom,var(--border)_1px,transparent_1px)] bg-[size:12px_12px]" }
            span { class: "bg-primary/30 absolute top-6 left-12 block size-3" }
            span { class: "bg-primary/20 absolute top-12 left-24 block size-3" }
        }
    }
}

fn illustration_thumb() -> Element {
    rsx! {
        div { class: "relative flex size-24 items-center justify-center",
            span { class: "border-foreground/15 absolute inset-0 rounded-full border" }
            span { class: "border-foreground/10 absolute inset-5 rounded-full border" }
            span { class: "keycap-3d flex size-7 items-center justify-center rounded-lg",
                span { class: "bg-primary block size-2.5 rounded-full" }
            }
            span { class: "absolute top-1 left-9",
                SeriesDot { series: 2 }
            }
            span { class: "absolute right-2 bottom-5",
                SeriesDot { series: 4 }
            }
            span { class: "absolute bottom-7 left-6",
                SeriesDot { series: 3 }
            }
        }
    }
}

fn text_effect_thumb() -> Element {
    rsx! {
        div { class: "flex items-center gap-1",
            span { class: "text-foreground text-3xl font-semibold",
                "Type"
            }
            span { class: "bg-primary block h-7 w-0.5 rounded-full" }
        }
    }
}

fn effect_thumb() -> Element {
    rsx! {
        div { class: "relative h-20 w-28",
            span { class: "bg-card hairline-ring ring-foreground/12 absolute inset-x-4 top-2 bottom-2 block origin-bottom -rotate-12 rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.05)]" }
            span { class: "bg-card hairline-ring ring-foreground/12 absolute inset-x-4 top-2 bottom-2 block origin-bottom rotate-12 rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.05)]" }
            span { class: "bg-card hairline-ring ring-foreground/12 absolute inset-x-4 top-1 bottom-3 flex flex-col gap-1.5 rounded-lg p-2 shadow-[0_1px_2px_rgb(0_0_0/0.05)]",
                StrongLine { class: "w-10" }
                Line { class: "w-12" }
            }
        }
    }
}

fn loading_thumb() -> Element {
    rsx! {
        div { class: "relative flex w-44 flex-col gap-2 overflow-hidden",
            div { class: "flex items-center gap-2",
                span { class: "bg-foreground/10 block size-6 rounded-full" }
                div { class: "flex flex-col gap-1.5",
                    Line { class: "w-20" }
                    Line { class: "w-12" }
                }
            }
            Line { class: "w-36" }
            Line { class: "w-28" }
            span { class: "via-card/80 absolute inset-y-0 left-12 block w-10 -skew-x-12 bg-gradient-to-r from-transparent to-transparent" }
        }
    }
}

fn ai_studio_thumb() -> Element {
    rsx! {
        div { class: "flex w-36 flex-col gap-2",
            div { class: "grid grid-cols-2 gap-1.5",
                div { class: cn(&[RAISED, "flex flex-col gap-1.5 p-2"]),
                    div { class: "flex items-center gap-1",
                        SeriesDot { series: 1 }
                        StrongLine { class: "w-8" }
                    }
                    Line { class: "w-12" }
                    Line { class: "w-9" }
                }
                div { class: cn(&[RAISED, "flex flex-col gap-1.5 p-2"]),
                    div { class: "flex items-center gap-1",
                        SeriesDot { series: 3 }
                        StrongLine { class: "w-8" }
                    }
                    Line { class: "w-10" }
                    Line { class: "w-12" }
                }
            }
            div { class: "relative flex h-4 items-center",
                span { class: "bg-foreground/10 block h-1 w-full rounded-full" }
                span { class: "bg-primary absolute left-0 block h-1 w-20 rounded-full" }
                span { class: "bg-card hairline-ring ring-foreground/20 absolute left-[4.6rem] block size-3.5 rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.14)]" }
            }
        }
    }
}

fn assistant_thumb() -> Element {
    rsx! {
        div { class: "relative h-24 w-40",
            div { class: "flex flex-col gap-2 pt-1",
                StrongLine { class: "w-16" }
                Line { class: "w-24" }
                Line { class: "w-20" }
                Line { class: "w-24" }
            }
            div { class: cn(&[RAISED, "absolute right-0 bottom-0 flex w-24 flex-col gap-2 p-2"]),
                div { class: "flex items-center gap-1.5",
                    Orb { color: "var(--series-1)" }
                    StrongLine { class: "w-10" }
                }
                span { class: "bg-primary/15 ms-auto block h-3 w-12 rounded-md rounded-br-xs" }
                Line { class: "w-16" }
            }
        }
    }
}

fn audio_player_thumb() -> Element {
    rsx! {
        div { class: "surface-raised flex w-36 flex-col gap-2 rounded-lg p-2",
            div { class: "flex items-center gap-2",
                MeshTile { seed: "low-tide", class: "size-7 rounded-md" }
                div { class: "flex flex-1 flex-col gap-1.5",
                    StrongLine { class: "w-12" }
                    Line { class: "w-8" }
                }
                span { class: "bg-primary block size-5 rounded-full" }
            }
            div { class: "flex h-5 items-center justify-between",
                span { class: "bg-primary block w-1 rounded-full h-2" }
                span { class: "bg-primary block w-1 rounded-full h-4" }
                span { class: "bg-primary block w-1 rounded-full h-3" }
                span { class: "bg-primary block w-1 rounded-full h-5" }
                span { class: "bg-primary block w-1 rounded-full h-3" }
                span { class: "bg-foreground/20 block w-1 rounded-full h-4" }
                span { class: "bg-foreground/20 block w-1 rounded-full h-2" }
                span { class: "bg-foreground/20 block w-1 rounded-full h-5" }
                span { class: "bg-foreground/20 block w-1 rounded-full h-3" }
                span { class: "bg-foreground/20 block w-1 rounded-full h-2" }
            }
        }
    }
}

fn auth_kit_thumb() -> Element {
    rsx! {
        div { class: cn(&[RAISED, "flex w-36 flex-col items-center gap-2 rounded-xl p-3"]),
            span { class: "keycap-3d block size-5 rounded-md" }
            StrongLine { class: "w-16" }
            div { class: "flex w-full justify-between",
                for index in 0..6 {
                    span {
                        key: "{index}",
                        class: "bg-card hairline-ring ring-foreground/15 block h-5 w-4 rounded-[4px]",
                    }
                }
            }
            span { class: cn(&[PRIMARY_PILL, "h-4 w-full rounded-md"]) }
        }
    }
}

fn avatar_generator_thumb() -> Element {
    rsx! {
        div { class: "flex items-center gap-2",
            Avatar { seed: "Mira Solberg", class: "size-8" }
            Avatar { seed: "Wen Zhao", class: "size-11" }
            Avatar { seed: "Noor Haddad", class: "size-8" }
        }
    }
}

fn carousel_thumb() -> Element {
    rsx! {
        div {
            class: "flex w-40 flex-col items-center gap-2",
            span {
                class: "flex w-full items-center justify-center gap-1.5",
                span {
                    class: "bg-foreground/[0.06] block h-12 w-6 rounded-md",
                }
                span {
                    class: "bg-card hairline-ring ring-border flex h-16 w-20 items-end rounded-lg p-2",
                    span {
                        class: "bg-foreground/25 block h-1.5 w-10 rounded-full",
                    }
                }
                span {
                    class: "bg-foreground/[0.06] block h-12 w-6 rounded-md",
                }
            }
            span {
                class: "flex gap-1",
                span {
                    class: "bg-foreground/20 block size-1.5 rounded-full",
                }
                span {
                    class: "bg-foreground block size-1.5 rounded-full",
                }
                span {
                    class: "bg-foreground/20 block size-1.5 rounded-full",
                }
            }
        }
    }
}

fn cascader_thumb() -> Element {
    rsx! {
        div { class: cn(&[RAISED, "flex w-40 overflow-hidden"]),
            div { class: "hairline-r border-border flex flex-1 flex-col gap-1.5 p-1.5",
                Line { class: "ml-1 w-7" }
                div {
                    class: "bg-foreground/[0.07] flex h-4 items-center justify-between rounded-xs px-1",
                    StrongLine { class: "w-6" }
                    ChevronRightIcon { class: "size-2.5" }
                }
                Line { class: "ml-1 w-5" }
                Line { class: "ml-1 w-8" }
            }
            div { class: "flex flex-1 flex-col gap-1.5 p-1.5",
                Line { class: "ml-1 w-8" }
                Line { class: "ml-1 w-6" }
                div { class: "bg-primary/12 flex h-4 items-center justify-between rounded-xs px-1",
                    StrongLine { class: "w-7" }
                    CheckIcon { class: "text-primary-ink size-2.5" }
                }
                Line { class: "ml-1 w-7" }
            }
        }
    }
}

fn color_picker_thumb() -> Element {
    rsx! {
        div { class: cn(&[RAISED, "flex w-28 flex-col gap-2 p-2"]),
            div { class: "relative h-10 rounded-md bg-linear-to-r from-card to-primary",
                span { class: "absolute top-2 right-3 block size-2.5 rounded-full border-2 border-white shadow-sm" }
            }
            div { class: "flex gap-1.5",
                SeriesDot { series: 1 }
                SeriesDot { series: 2 }
                SeriesDot { series: 3 }
                SeriesDot { series: 4 }
                SeriesDot { series: 5 }
            }
        }
    }
}

fn command_palette_thumb() -> Element {
    rsx! {
        div { class: cn(&[RAISED, "flex w-40 flex-col gap-1.5 p-2"]),
            div { class: "hairline-b border-border flex h-5 items-center gap-1.5 pb-1.5",
                SearchIcon { class: "text-muted-foreground size-3" }
                StrongLine { class: "w-12" }
            }
            div { class: "bg-primary/12 flex h-5 items-center gap-2 rounded-md px-1.5",
                span { class: "bg-primary/60 block size-2.5 rounded-xs" }
                StrongLine { class: "w-14" }
            }
            div { class: "flex h-4 items-center gap-2 px-1.5",
                span { class: "bg-foreground/15 block size-2.5 rounded-xs" }
                Line { class: "w-10" }
            }
            div { class: "flex h-4 items-center gap-2 px-1.5",
                span { class: "bg-foreground/15 block size-2.5 rounded-xs" }
                Line { class: "w-16" }
            }
        }
    }
}

fn context_menu_thumb() -> Element {
    rsx! {
        div {
            class: "relative h-24 w-36",
            span {
                class: "bg-card hairline-ring ring-border absolute start-0 top-0 flex h-20 w-28 flex-col gap-2 rounded-lg p-2.5",
                span {
                    class: "bg-foreground/25 block h-1.5 w-12 rounded-full",
                }
                span {
                    class: "bg-foreground/10 block h-1.5 w-20 rounded-full",
                }
                span {
                    class: "bg-foreground/10 block h-1.5 w-16 rounded-full",
                }
            }
            span {
                class: "surface-raised absolute end-0 bottom-0 flex w-20 flex-col gap-1 rounded-lg p-1.5",
                span {
                    class: "bg-foreground/[0.06] flex h-4 items-center rounded-sm px-1",
                    span {
                        class: "bg-foreground/25 block h-1.5 w-10 rounded-full",
                    }
                }
                span {
                    class: "flex h-4 items-center px-1",
                    span {
                        class: "bg-foreground/10 block h-1.5 w-12 rounded-full",
                    }
                }
                span {
                    class: "flex h-4 items-center px-1",
                    span {
                        class: "bg-foreground/10 block h-1.5 w-8 rounded-full",
                    }
                }
            }
        }
    }
}

fn crypto_thumb() -> Element {
    rsx! {
        div { class: cn(&[RAISED, "flex w-36 flex-col gap-2.5 rounded-xl p-3"]),
            div { class: "flex items-center justify-between",
                StrongLine { class: "h-2.5 w-14" }
                Line { class: "w-6" }
            }
            svg { "viewBox": "0 0 120 28", "aria-hidden": "true", class: "text-primary h-7 w-full",
                path {
                    "d": "M2 24 20 18 38 21 58 11 78 14 98 6 118 3",
                    "fill": "none",
                    "stroke": "currentColor",
                    "stroke-width": "2",
                    "stroke-linecap": "round",
                    "stroke-linejoin": "round",
                }
            }
            div { class: "flex items-center gap-2",
                SeriesDot { series: 1 }
                Line { class: "w-12" }
                StrongLine { class: "ms-auto w-6" }
            }
            div { class: "flex items-center gap-2",
                SeriesDot { series: 2 }
                Line { class: "w-9" }
                StrongLine { class: "ms-auto w-8" }
            }
        }
    }
}

fn data_grid_thumb() -> Element {
    rsx! {
        div { class: cn(&[RAISED, "flex w-40 flex-col overflow-hidden"]),
            div {
                class: "bg-foreground/[0.03] hairline-b border-border flex h-5 items-center gap-3 px-2",
                StrongLine { class: "w-10" }
                StrongLine { class: "w-6" }
                StrongLine { class: "ms-auto w-7" }
            }
            div { class: "hairline-b border-border flex h-5 items-center gap-3 px-2",
                Line { class: "w-12" }
                Line { class: "w-6" }
                Line { class: "ms-auto w-5" }
            }
            div { class: "bg-primary/10 hairline-b border-border flex h-5 items-center gap-3 px-2",
                Line { class: "w-9" }
                Line { class: "w-7" }
                span { class: "ring-primary bg-card ms-auto block h-3 w-8 rounded-xs ring-2" }
            }
            div { class: "flex h-5 items-center gap-3 px-2",
                Line { class: "w-11" }
                Line { class: "w-5" }
                Line { class: "ms-auto w-6" }
            }
        }
    }
}

fn diff_viewer_thumb() -> Element {
    rsx! {
        div { class: cn(&[RAISED, "grid w-40 grid-cols-2 overflow-hidden"]),
            div { class: "hairline-r border-border flex flex-col",
                div { class: "flex h-5 items-center px-2", Line { class: "w-10" } }
                div { class: "bg-destructive/12 flex h-5 items-center px-2",
                    StrongLine { class: "w-12" }
                }
                div { class: "flex h-5 items-center px-2", Line { class: "w-8" } }
                div { class: "flex h-5 items-center px-2", Line { class: "w-11" } }
            }
            div { class: "flex flex-col",
                div { class: "flex h-5 items-center px-2", Line { class: "w-10" } }
                div { class: "bg-success/15 flex h-5 items-center px-2",
                    StrongLine { class: "w-14" }
                }
                div { class: "bg-success/15 flex h-5 items-center px-2",
                    StrongLine { class: "w-9" }
                }
                div { class: "flex h-5 items-center px-2", Line { class: "w-11" } }
            }
        }
    }
}

fn dock_thumb() -> Element {
    rsx! {
        div { class: "flex h-24 w-40 flex-col items-center justify-end",
            div { class: cn(&[RAISED, "flex items-end gap-1.5 rounded-xl p-1.5"]),
                span { class: "bg-foreground/10 block size-5 rounded-md" }
                span { class: "bg-chart-2/40 block size-6 rounded-md" }
                span { class: "bg-primary block size-9 rounded-lg" }
                span { class: "bg-chart-3/40 block size-6 rounded-md" }
                span { class: "bg-foreground/10 block size-5 rounded-md" }
            }
        }
    }
}

fn drawer_thumb() -> Element {
    rsx! {
        div {
            class: "bg-foreground/[0.06] relative flex h-28 w-24 items-end overflow-hidden rounded-xl p-1",
            span {
                class: "bg-card hairline-ring ring-border flex w-full flex-col items-center gap-2 rounded-lg p-2",
                span {
                    class: "bg-foreground/20 block h-1 w-6 rounded-full",
                }
                span {
                    class: "flex w-full flex-col gap-1.5",
                    span {
                        class: "bg-foreground/25 block h-1.5 w-10 rounded-full",
                    }
                    span {
                        class: "bg-foreground/10 block h-1.5 w-14 rounded-full",
                    }
                }
                span {
                    class: "bg-primary block h-4 w-full rounded-md",
                }
            }
        }
    }
}

fn editor_thumb() -> Element {
    rsx! {
        div { class: "flex w-36 flex-col items-start gap-1.5",
            div { class: cn(&[RAISED, "flex items-center gap-1.5 px-1.5 py-1"]),
                span { class: "bg-foreground/40 block h-2.5 w-1 rounded-full" }
                span { class: "bg-foreground/25 block h-2.5 w-0.5 rotate-12 rounded-full" }
                span { class: "bg-primary block size-2.5 rounded-[3px]" }
            }
            StrongLine { class: "w-20" }
            div { class: "flex items-center gap-1",
                Line { class: "w-8" }
                span { class: "bg-primary/25 block h-2.5 w-14 rounded-[2px]" }
                Line { class: "w-6" }
            }
            Line { class: "w-28" }
            Line { class: "w-16" }
        }
    }
}

fn emoji_picker_thumb() -> Element {
    rsx! {
        div { class: cn(&[RAISED, "flex w-32 flex-col gap-2 p-2"]),
            div { class: "bg-foreground/[0.05] flex h-5 items-center gap-1 rounded-md px-1.5",
                SearchIcon { class: "text-muted-foreground size-3" }
                Line { class: "w-10" }
            }
            div { class: "grid grid-cols-5 justify-items-center gap-1.5",
                Orb { color: "var(--series-1)" }
                Orb { color: "var(--series-2)" }
                Orb { color: "var(--series-3)" }
                Orb { color: "var(--series-4)" }
                Orb { color: "var(--series-5)" }
                Orb { color: "var(--series-3)" }
                Orb { color: "var(--series-5)" }
                Orb { color: "var(--series-1)" }
                Orb { color: "var(--series-4)" }
                Orb { color: "var(--series-2)" }
            }
        }
    }
}

fn gantt_thumb() -> Element {
    rsx! {
        div {
            class: "bg-card hairline-ring ring-border relative flex h-24 w-40 flex-col justify-center gap-2 overflow-hidden rounded-lg px-2",
            span {
                class: "bg-primary absolute inset-y-0 start-20 block w-px",
            }
            span {
                style: "background:color-mix(in oklab, var(--series-4) 45%, var(--card))",
                class: "relative block h-3 w-14 rounded-sm",
            }
            span {
                style: "background:color-mix(in oklab, var(--series-1) 45%, var(--card))",
                class: "relative block h-3 ms-8 w-16 rounded-sm",
            }
            span {
                style: "background:color-mix(in oklab, var(--series-2) 45%, var(--card))",
                class: "relative block h-3 ms-18 w-12 rounded-sm",
            }
            span {
                style: "background:var(--series-2)",
                class: "relative ms-30 block size-2.5 rotate-45 rounded-[2px]",
            }
        }
    }
}

fn kanban_thumb() -> Element {
    rsx! {
        div {
            class: "flex h-24 w-40 items-stretch gap-1.5",
            span {
                class: "bg-foreground/[0.04] flex flex-1 flex-col gap-1 rounded-md p-1",
                span {
                    class: "flex items-center gap-1 px-0.5",
                    span {
                        style: "background:var(--series-3)",
                        class: "block size-1.5 shrink-0 rounded-full",
                    }
                    span {
                        class: "bg-foreground/10 block h-1.5 w-5 rounded-full",
                    }
                }
                span {
                    class: "bg-card hairline-ring ring-border flex flex-col gap-1 rounded-md p-1.5",
                    span {
                        class: "bg-foreground/25 block h-1.5 w-6 rounded-full",
                    }
                }
                span {
                    class: "bg-card hairline-ring ring-border flex flex-col gap-1 rounded-md p-1.5",
                    span {
                        class: "bg-foreground/25 block h-1.5 w-5 rounded-full",
                    }
                }
            }
            span {
                class: "bg-primary/10 relative flex flex-1 flex-col gap-1 rounded-md p-1",
                span {
                    class: "flex items-center gap-1 px-0.5",
                    span {
                        style: "background:var(--series-1)",
                        class: "block size-1.5 shrink-0 rounded-full",
                    }
                    span {
                        class: "bg-foreground/10 block h-1.5 w-5 rounded-full",
                    }
                }
                span {
                    class: "bg-card hairline-ring ring-border flex flex-col gap-1 rounded-md p-1.5",
                    span {
                        class: "bg-foreground/25 block h-1.5 w-6 rounded-full",
                    }
                }
                span {
                    class: "surface-raised flex w-11 -rotate-3 rounded-md p-1.5",
                    span {
                        class: "bg-foreground/25 block h-1.5 w-7 rounded-full",
                    }
                }
            }
            span {
                class: "bg-foreground/[0.04] flex flex-1 flex-col gap-1 rounded-md p-1",
                span {
                    class: "flex items-center gap-1 px-0.5",
                    span {
                        style: "background:var(--series-2)",
                        class: "block size-1.5 shrink-0 rounded-full",
                    }
                    span {
                        class: "bg-foreground/10 block h-1.5 w-5 rounded-full",
                    }
                }
                span {
                    class: "bg-card hairline-ring ring-border flex flex-col gap-1 rounded-md p-1.5",
                    span {
                        class: "bg-foreground/25 block h-1.5 w-5 rounded-full",
                    }
                }
            }
        }
    }
}

fn menubar_thumb() -> Element {
    rsx! {
        div {
            class: "flex w-36 flex-col gap-1.5",
            span {
                class: "bg-card hairline-ring ring-border flex h-7 items-center gap-1 rounded-lg px-1.5",
                span {
                    class: "bg-foreground/[0.08] flex h-4 items-center rounded-sm px-1.5",
                    span {
                        class: "bg-foreground/25 block h-1.5 w-5 rounded-full",
                    }
                }
                span {
                    class: "flex px-1.5",
                    span {
                        class: "bg-foreground/10 block h-1.5 w-5 rounded-full",
                    }
                }
                span {
                    class: "flex px-1.5",
                    span {
                        class: "bg-foreground/10 block h-1.5 w-5 rounded-full",
                    }
                }
            }
            span {
                class: "surface-raised flex w-20 flex-col gap-2 rounded-lg p-2",
                span {
                    class: "flex justify-between",
                    span {
                        class: "bg-foreground/25 block h-1.5 w-8 rounded-full",
                    }
                    span {
                        class: "bg-foreground/10 block h-1.5 w-3 rounded-full",
                    }
                }
                span {
                    class: "flex justify-between",
                    span {
                        class: "bg-foreground/10 block h-1.5 w-10 rounded-full",
                    }
                    span {
                        class: "bg-foreground/10 block h-1.5 w-3 rounded-full",
                    }
                }
                span {
                    class: "flex justify-between",
                    span {
                        class: "bg-foreground/10 block h-1.5 w-7 rounded-full",
                    }
                    span {
                        class: "bg-foreground/10 block h-1.5 w-3 rounded-full",
                    }
                }
            }
        }
    }
}

fn notes_thumb() -> Element {
    rsx! {
        div { class: "flex items-start gap-2",
            div { class: cn(&[RAISED, "flex h-16 w-16 flex-col gap-1.5 p-2 -rotate-3"]),
                StrongLine { class: "w-8" }
                Line { class: "w-10" }
                Line { class: "w-7" }
            }
            div { class: cn(&[RAISED, "mt-2 flex h-16 w-16 flex-col gap-1.5 p-2 rotate-2"]),
                StrongLine { class: "w-6" }
                div { class: "flex items-center gap-1",
                    MiniCheck { checked: true }
                    Line { class: "w-6" }
                }
                div { class: "flex items-center gap-1",
                    MiniCheck { checked: false }
                    Line { class: "w-7" }
                }
            }
        }
    }
}

fn number_field_thumb() -> Element {
    rsx! {
        div {
            class: "bg-card hairline-ring ring-border flex h-9 w-32 items-center rounded-lg",
            span {
                class: "hairline-r border-border flex h-full w-8 items-center justify-center",
                span {
                    class: "bg-foreground/50 block h-px w-2.5",
                }
            }
            span {
                class: "flex-1 text-center text-sm font-medium tabular-nums",
                "24"
            }
            span {
                class: "hairline-l border-border relative flex h-full w-8 items-center justify-center",
                span {
                    class: "bg-foreground/50 absolute block h-px w-2.5",
                }
                span {
                    class: "bg-foreground/50 absolute block h-2.5 w-px",
                }
            }
        }
    }
}

fn payment_thumb() -> Element {
    rsx! {
        div { class: "flex w-36 flex-col gap-2",
            div { class: "bg-primary flex h-18 flex-col justify-between rounded-lg p-2.5",
                span { class: "block h-3 w-4 rounded-[3px] bg-white/30" }
                div { class: "flex gap-1.5",
                    span { class: "block h-1.5 w-5 rounded-full bg-white/50" }
                    span { class: "block h-1.5 w-5 rounded-full bg-white/50" }
                    span { class: "block h-1.5 w-5 rounded-full bg-white/50" }
                    span { class: "block h-1.5 w-5 rounded-full bg-white/80" }
                }
            }
            div { class: "grid grid-cols-2 gap-2",
                div { class: FIELD,
                    Line { class: "w-8" }
                }
                div { class: FIELD,
                    Line { class: "w-5" }
                }
            }
        }
    }
}

fn phone_input_thumb() -> Element {
    rsx! {
        div {
            class: "bg-card hairline-ring ring-border flex h-9 w-36 items-center gap-2 rounded-lg px-2.5",
            span {
                class: "bg-foreground/[0.06] text-muted-foreground rounded-sm px-1 text-xs tabular-nums",
                "+33"
            }
            span {
                class: "text-xs font-medium tabular-nums",
                "6 12 34"
            }
            span {
                class: "bg-primary block h-3.5 w-px",
            }
        }
    }
}

fn query_builder_thumb() -> Element {
    rsx! {
        div { class: "flex w-40 flex-col gap-1.5",
            div { class: "flex items-center gap-1.5",
                span {
                    class: "bg-primary/12 text-primary-ink flex h-4 items-center rounded-full px-1.5",
                    StrongLine { class: "w-4" }
                }
                Line { class: "w-14" }
            }
            div { class: "border-border ml-2 flex flex-col gap-1.5 border-l pl-2.5",
                div { class: cn(&[RAISED, "flex h-5 items-center gap-1.5 rounded-md px-1.5"]),
                    StrongLine { class: "w-7" }
                    Line { class: "w-4" }
                    StrongLine { class: "w-9" }
                }
                div { class: cn(&[RAISED, "flex h-5 items-center gap-1.5 rounded-md px-1.5"]),
                    StrongLine { class: "w-9" }
                    Line { class: "w-4" }
                    StrongLine { class: "w-5" }
                }
            }
        }
    }
}

fn questionnaire_thumb() -> Element {
    rsx! {
        div { class: cn(&[RAISED, "flex w-36 flex-col gap-2 p-3"]),
            div { class: "bg-foreground/10 h-1 w-full overflow-hidden rounded-full",
                span { class: "bg-primary block h-full w-3/5 rounded-full" }
            }
            StrongLine { class: "w-20" }
            div {
                class: "bg-primary/12 ring-primary flex h-5 items-center gap-1.5 rounded-md px-1.5 ring-1",
                MiniCheck { checked: true }
                StrongLine { class: "w-12" }
            }
            div {
                class: "hairline-ring ring-border flex h-5 items-center gap-1.5 rounded-md px-1.5",
                MiniCheck { checked: false }
                Line { class: "w-14" }
            }
        }
    }
}

fn rating_thumb() -> Element {
    rsx! {
        div {
            class: "bg-card hairline-ring ring-border flex flex-col items-center gap-2.5 rounded-xl px-4 py-3",
            span {
                class: "flex gap-1",
                svg {
                    "viewBox": "0 0 16 16",
                    "fill": "currentColor",
                    class: "size-5 text-primary",
                    path { "d": "M8 1.6l2 4.2 4.6.6-3.4 3.1.9 4.5L8 11.8 3.9 14l.9-4.5L1.4 6.4 6 5.8z" }
                }
                svg {
                    "viewBox": "0 0 16 16",
                    "fill": "currentColor",
                    class: "size-5 text-primary",
                    path { "d": "M8 1.6l2 4.2 4.6.6-3.4 3.1.9 4.5L8 11.8 3.9 14l.9-4.5L1.4 6.4 6 5.8z" }
                }
                svg {
                    "viewBox": "0 0 16 16",
                    "fill": "currentColor",
                    class: "size-5 text-primary",
                    path { "d": "M8 1.6l2 4.2 4.6.6-3.4 3.1.9 4.5L8 11.8 3.9 14l.9-4.5L1.4 6.4 6 5.8z" }
                }
                svg {
                    "viewBox": "0 0 16 16",
                    "fill": "currentColor",
                    class: "size-5 text-primary",
                    path { "d": "M8 1.6l2 4.2 4.6.6-3.4 3.1.9 4.5L8 11.8 3.9 14l.9-4.5L1.4 6.4 6 5.8z" }
                }
                svg {
                    "viewBox": "0 0 16 16",
                    "fill": "currentColor",
                    class: "size-5 text-foreground/15",
                    path { "d": "M8 1.6l2 4.2 4.6.6-3.4 3.1.9 4.5L8 11.8 3.9 14l.9-4.5L1.4 6.4 6 5.8z" }
                }
            }
            span {
                class: "bg-foreground/10 block h-1.5 w-16 rounded-full",
            }
        }
    }
}

fn resizable_thumb() -> Element {
    rsx! {
        div {
            class: "bg-card hairline-ring ring-border flex h-24 w-36 overflow-hidden rounded-lg",
            span {
                class: "flex w-12 flex-col gap-1.5 p-2",
                span {
                    class: "bg-foreground/25 block h-1.5 w-6 rounded-full",
                }
                span {
                    class: "bg-foreground/10 block h-1.5 w-8 rounded-full",
                }
                span {
                    class: "bg-foreground/10 block h-1.5 w-5 rounded-full",
                }
            }
            span {
                class: "bg-primary relative flex w-px items-center justify-center",
                span {
                    class: "bg-card hairline-ring ring-primary absolute block h-5 w-1.5 rounded-full",
                }
            }
            span {
                class: "bg-foreground/[0.03] flex flex-1 flex-col gap-1.5 p-2",
                span {
                    class: "bg-foreground/25 block h-1.5 w-12 rounded-full",
                }
                span {
                    class: "bg-foreground/10 block h-1.5 w-16 rounded-full",
                }
                span {
                    class: "bg-foreground/10 block h-1.5 w-14 rounded-full",
                }
                span {
                    class: "bg-foreground/10 block h-1.5 w-9 rounded-full",
                }
            }
        }
    }
}

fn scrollspy_thumb() -> Element {
    rsx! {
        div { class: "flex w-40 gap-4",
            div { class: "border-border flex flex-col gap-2.5 border-l pl-2.5",
                Line { class: "w-8" }
                span { class: "bg-primary -ml-3 block h-2 w-0.5 rounded-full" }
                Line { class: "w-9" }
                Line { class: "w-6" }
            }
            div { class: "flex flex-1 flex-col gap-2",
                StrongLine { class: "w-14" }
                Line { class: "w-full" }
                Line { class: "w-16" }
                StrongLine { class: "mt-1 w-10" }
                Line { class: "w-full" }
                Line { class: "w-12" }
            }
        }
    }
}

fn sidebar_thumb() -> Element {
    rsx! {
        div { class: cn(&[RAISED, "flex h-24 w-40 overflow-hidden"]),
            div { class: "bg-foreground/[0.04] flex w-14 flex-col gap-1.5 p-2",
                span { class: "chip-3d mb-1 block size-3.5 rounded-[4px] [--chip:var(--primary)]" }
                span { class: "bg-foreground/[0.08] -mx-1 flex h-3.5 items-center rounded-[4px] px-1",
                    StrongLine { class: "w-7" }
                }
                Line { class: "w-8" }
                Line { class: "w-6" }
                span { class: "mt-auto flex items-center gap-1",
                    span { class: "bg-foreground/15 block size-3 rounded-full" }
                    Line { class: "w-5" }
                }
            }
            div { class: "flex flex-1 flex-col gap-2 p-2.5",
                StrongLine { class: "w-10" }
                Line { class: "w-full" }
                Line { class: "w-14" }
                Line { class: "w-16" }
            }
        }
    }
}

fn signature_thumb() -> Element {
    rsx! {
        div { class: "flex w-32 flex-col gap-2",
            svg { "viewBox": "0 0 120 40", fill: "none", class: "text-foreground/70 border-foreground/15 w-full border-b",
                path { d: "M6 30C14 6 24 2 22 18S10 36 18 30 34 12 38 16 32 32 42 26 54 14 56 20 58 32 70 24 84 16 114 22", stroke: "currentColor", "stroke-width": "2", "stroke-linecap": "round" }
            }
            div { class: "flex items-center justify-between",
                Line { class: "w-14" }
                span { class: cn(&[PRIMARY_PILL, "w-10"]) }
            }
        }
    }
}

fn sortable_thumb() -> Element {
    rsx! {
        div {
            class: "flex w-32 flex-col gap-1.5",
            span {
                class: "bg-card hairline-ring ring-border flex h-7 items-center gap-2 rounded-md px-2",
                span {
                    style: "background:var(--series-1)",
                    class: "block size-2 shrink-0 rounded-full",
                }
                span {
                    class: "bg-foreground/10 block h-1.5 w-14 rounded-full",
                }
            }
            span {
                class: "surface-raised flex h-7 translate-x-2 -rotate-2 items-center gap-2 rounded-md px-2",
                span {
                    style: "background:var(--series-2)",
                    class: "block size-2 shrink-0 rounded-full",
                }
                span {
                    class: "bg-foreground/25 block h-1.5 w-16 rounded-full",
                }
            }
            span {
                class: "bg-card hairline-ring ring-border flex h-7 items-center gap-2 rounded-md px-2",
                span {
                    style: "background:var(--series-4)",
                    class: "block size-2 shrink-0 rounded-full",
                }
                span {
                    class: "bg-foreground/10 block h-1.5 w-12 rounded-full",
                }
            }
        }
    }
}

fn tags_input_thumb() -> Element {
    rsx! {
        div {
            class: "bg-card hairline-ring ring-border flex w-36 flex-wrap items-center gap-1 rounded-lg p-2",
            span {
                class: "bg-foreground/[0.06] flex h-5 items-center rounded-sm px-1.5",
                span {
                    class: "bg-foreground/25 block h-1.5 w-8 rounded-full",
                }
            }
            span {
                class: "bg-foreground/[0.06] flex h-5 items-center rounded-sm px-1.5",
                span {
                    class: "bg-foreground/25 block h-1.5 w-5 rounded-full",
                }
            }
            span {
                class: "bg-foreground/[0.06] flex h-5 items-center rounded-sm px-1.5",
                span {
                    class: "bg-foreground/25 block h-1.5 w-10 rounded-full",
                }
            }
            span {
                class: "bg-primary block h-3.5 w-px",
            }
        }
    }
}

fn time_picker_thumb() -> Element {
    rsx! {
        div {
            class: "surface-raised relative flex h-24 w-24 items-center justify-center gap-3 rounded-xl text-xs tabular-nums",
            span {
                class: "bg-foreground/[0.06] absolute inset-x-1.5 block h-6 rounded-md",
            }
            span {
                class: "relative flex flex-col items-center gap-2",
                span {
                    class: "text-muted-foreground/60",
                    "08"
                }
                span {
                    class: "font-medium",
                    "09"
                }
                span {
                    class: "text-muted-foreground/60",
                    "10"
                }
            }
            span {
                class: "relative flex flex-col items-center gap-2",
                span {
                    class: "text-muted-foreground/60",
                    "15"
                }
                span {
                    class: "font-medium",
                    "30"
                }
                span {
                    class: "text-muted-foreground/60",
                    "45"
                }
            }
        }
    }
}

fn tour_thumb() -> Element {
    rsx! {
        div { class: "relative h-24 w-40",
            div { class: cn(&[RAISED, "absolute inset-x-0 top-0 flex h-16 gap-2 p-2 opacity-60"]),
                Line { class: "w-8" }
                Line { class: "w-12" }
            }
            span {
                class: "bg-card ring-primary absolute top-1.5 right-2 flex h-5 w-10 items-center justify-center rounded-md ring-2",
                StrongLine { class: "w-6" }
            }
            div { class: cn(&[RAISED, "absolute right-2 bottom-0 flex w-24 flex-col gap-1.5 p-2"]),
                StrongLine { class: "w-12" }
                Line { class: "w-full" }
                div { class: "flex items-center justify-between",
                    div { class: "flex gap-0.5",
                        span { class: "bg-primary block size-1 rounded-full" }
                        span { class: "bg-foreground/20 block size-1 rounded-full" }
                        span { class: "bg-foreground/20 block size-1 rounded-full" }
                    }
                    span { class: "bg-primary block h-2.5 w-6 rounded-xs" }
                }
            }
        }
    }
}

fn trace_thumb() -> Element {
    rsx! {
        div { class: "flex w-40 flex-col gap-2",
            div { class: "flex items-center gap-2",
                Line { class: "w-8" }
                span { class: "block h-2.5 w-28 rounded-xs", style: series_fill(1) }
            }
            div { class: "flex items-center gap-2",
                Line { class: "w-8" }
                span { class: "ml-1 block h-2.5 w-10 rounded-xs", style: series_fill(2) }
            }
            div { class: "flex items-center gap-2",
                Line { class: "w-8" }
                span { class: "ml-9 block h-2.5 w-14 rounded-xs", style: series_fill(3) }
            }
            div { class: "flex items-center gap-2",
                Line { class: "w-8" }
                span { class: "ml-23 block h-2.5 w-5 rounded-xs", style: series_fill(4) }
            }
        }
    }
}

const TRADING_CANDLES: [&str; 7] = [
    "border-success bg-card block w-2 rounded-[2px] border-[1.5px] h-5 mb-3",
    "bg-destructive block w-2 rounded-[2px] h-7 mb-2",
    "border-success bg-card block w-2 rounded-[2px] border-[1.5px] h-4 mb-5",
    "border-success bg-card block w-2 rounded-[2px] border-[1.5px] h-8 mb-4",
    "bg-destructive block w-2 rounded-[2px] h-5 mb-7",
    "border-success bg-card block w-2 rounded-[2px] border-[1.5px] h-9 mb-6",
    "border-success bg-card block w-2 rounded-[2px] border-[1.5px] h-6 mb-9",
];

fn trading_thumb() -> Element {
    rsx! {
        div { class: cn(&[RAISED, "relative flex w-36 flex-col gap-2 rounded-xl p-3"]),
            div { class: "flex items-center justify-between",
                StrongLine { class: "w-10" }
                span { class: "bg-success/15 block h-3 w-7 rounded-[4px]" }
            }
            div { class: "relative flex h-16 items-end justify-between",
                for candle in TRADING_CANDLES {
                    span { key: "{candle}", class: candle }
                }
                span { class: "border-primary/60 absolute inset-x-0 top-4 border-t border-dashed" }
            }
        }
    }
}

fn user_menu_thumb() -> Element {
    rsx! {
        div { class: "flex flex-col items-start gap-1.5",
            div { class: cn(&[RAISED, "flex w-36 items-center gap-2 p-1.5"]),
                Avatar { seed: "Naomi Adler", class: "size-5" }
                span { class: "flex flex-1 flex-col gap-1",
                    StrongLine { class: "w-12" }
                    Line { class: "w-8" }
                }
                ChevronsUpDownIcon { class: "text-muted-foreground size-3" }
            }
            div { class: cn(&[RAISED, "flex w-36 flex-col gap-1 p-1"]),
                div { class: "bg-foreground/5 flex h-4 items-center justify-between rounded-[4px] px-1.5",
                    Line { class: "w-12" }
                    span { class: "bg-success block size-1.5 rounded-full" }
                }
                div { class: "flex h-4 items-center px-1.5",
                    Line { class: "w-16" }
                }
                div { class: "flex h-4 items-center px-1.5",
                    Line { class: "w-9" }
                }
            }
        }
    }
}

fn video_player_thumb() -> Element {
    rsx! {
        div { class: "surface-raised flex w-36 flex-col gap-2 rounded-lg p-1.5",
            div { class: "relative h-16 overflow-hidden rounded-md",
                MeshTile { seed: "first-ferry", class: "size-full rounded-md" }
                span { class: "bg-card absolute top-1/2 left-1/2 block size-6 -translate-x-1/2 -translate-y-1/2 rounded-full" }
            }
            div { class: "flex h-1 gap-0.5",
                span { class: "bg-primary block w-10 rounded-full" }
                span { class: "bg-foreground/15 block flex-1 rounded-full" }
                span { class: "bg-foreground/15 block w-6 rounded-full" }
            }
            div { class: "flex items-center justify-between",
                StrongLine { class: "w-12" }
                Line { class: "w-6" }
            }
        }
    }
}

fn workspace_switcher_thumb() -> Element {
    rsx! {
        div { class: cn(&[RAISED, "flex w-36 flex-col gap-1 p-1"]),
            div { class: "bg-foreground/5 flex h-6 items-center gap-2 rounded-[5px] px-1.5",
                MeshTile { seed: "Halden", class: "size-4 rounded-[4px]" }
                StrongLine { class: "w-12" }
                span { class: "text-foreground ms-auto [&_svg]:size-3",
                    CheckIcon {}
                }
            }
            div { class: "flex h-6 items-center gap-2 px-1.5",
                MeshTile { seed: "Harbor Freight Co", class: "size-4 rounded-[4px]" }
                Line { class: "w-16" }
            }
            div { class: "flex h-6 items-center gap-2 px-1.5",
                MeshTile { seed: "Side projects", class: "size-4 rounded-[4px]" }
                Line { class: "w-10" }
            }
        }
    }
}

fn border_thumb() -> Element {
    rsx! {
        div { class: "relative h-20 w-32",
            span { class: "bg-card hairline-ring ring-foreground/12 shadow-[0_1px_2px_rgb(0_0_0/0.05)] absolute inset-0 flex flex-col gap-1.5 rounded-xl p-3",
                StrongLine { class: "w-12" }
                Line { class: "w-20" }
                Line { class: "w-14" }
            }
            span { class: "bg-primary absolute -top-px left-6 block h-0.5 w-14 rounded-full" }
            span { class: "bg-primary/40 absolute top-6 -right-px block h-9 w-0.5 rounded-full" }
        }
    }
}

fn number_thumb() -> Element {
    rsx! {
        div { class: "text-foreground flex items-center text-3xl font-semibold tabular-nums",
            span {
                "1"
            }
            span { class: "bg-card hairline-ring ring-foreground/12 mx-1 flex h-14 w-8 flex-col items-center justify-center overflow-hidden rounded-lg leading-8 shadow-[0_1px_2px_rgb(0_0_0/0.05)]",
                span { class: "text-foreground/25",
                    "7"
                }
                span { class: "text-primary",
                    "8"
                }
                span { class: "text-foreground/25",
                    "9"
                }
            }
            span {
                "4"
            }
        }
    }
}

fn scroll_thumb() -> Element {
    rsx! {
        div { class: "relative h-24 w-32",
            span { class: "bg-card hairline-ring ring-foreground/12 shadow-[0_1px_2px_rgb(0_0_0/0.05)] absolute inset-0 flex flex-col gap-1.5 overflow-hidden rounded-lg p-3 pt-4",
                StrongLine { class: "w-12" }
                Line { class: "w-20" }
                Line { class: "w-16" }
                Line { class: "w-20" }
                Line { class: "w-10" }
            }
            span { class: "bg-foreground/10 absolute inset-x-0 top-0 block h-1 rounded-t-lg" }
            span { class: "bg-primary absolute top-0 left-0 block h-1 w-16 rounded-tl-lg" }
            span { class: "bg-foreground/25 absolute top-5 right-1 block h-7 w-1 rounded-full" }
        }
    }
}

fn marquee_thumb() -> Element {
    rsx! {
        div { class: "flex w-40 flex-col gap-2 overflow-hidden [mask-image:linear-gradient(to_right,transparent,black_20%,black_80%,transparent)]",
            div { class: "flex -translate-x-4 gap-2",
                span { class: "bg-card hairline-ring ring-foreground/12 shadow-[0_1px_2px_rgb(0_0_0/0.05)] flex h-7 w-16 shrink-0 items-center gap-1.5 rounded-lg px-2",
                    span { class: "bg-(--series-1) block size-2.5 shrink-0 rounded-full" }
                    Line { class: "w-7" }
                }
                span { class: "bg-card hairline-ring ring-foreground/12 shadow-[0_1px_2px_rgb(0_0_0/0.05)] flex h-7 w-16 shrink-0 items-center gap-1.5 rounded-lg px-2",
                    span { class: "bg-(--series-2) block size-2.5 shrink-0 rounded-full" }
                    Line { class: "w-7" }
                }
                span { class: "bg-card hairline-ring ring-foreground/12 shadow-[0_1px_2px_rgb(0_0_0/0.05)] flex h-7 w-16 shrink-0 items-center gap-1.5 rounded-lg px-2",
                    span { class: "bg-(--series-3) block size-2.5 shrink-0 rounded-full" }
                    Line { class: "w-7" }
                }
            }
            div { class: "flex -translate-x-10 gap-2",
                span { class: "bg-card hairline-ring ring-foreground/12 shadow-[0_1px_2px_rgb(0_0_0/0.05)] flex h-7 w-16 shrink-0 items-center gap-1.5 rounded-lg px-2",
                    span { class: "bg-(--series-4) block size-2.5 shrink-0 rounded-full" }
                    Line { class: "w-7" }
                }
                span { class: "bg-card hairline-ring ring-foreground/12 shadow-[0_1px_2px_rgb(0_0_0/0.05)] flex h-7 w-16 shrink-0 items-center gap-1.5 rounded-lg px-2",
                    span { class: "bg-(--series-5) block size-2.5 shrink-0 rounded-full" }
                    Line { class: "w-7" }
                }
                span { class: "bg-card hairline-ring ring-foreground/12 shadow-[0_1px_2px_rgb(0_0_0/0.05)] flex h-7 w-16 shrink-0 items-center gap-1.5 rounded-lg px-2",
                    span { class: "bg-(--series-1) block size-2.5 shrink-0 rounded-full" }
                    Line { class: "w-7" }
                }
            }
        }
    }
}

fn image_thumb() -> Element {
    rsx! {
        div { class: "bg-foreground/[0.06] hairline-ring ring-foreground/12 relative h-20 w-32 overflow-hidden rounded-lg",
            span { class: "bg-foreground/15 absolute -bottom-6 left-2 block size-16 rotate-45 rounded-md" }
            span { class: "bg-foreground/25 absolute -right-2 -bottom-8 block size-16 rotate-45 rounded-md" }
            span { class: "bg-primary/20 absolute inset-y-0 left-0 block w-1/2" }
            span { class: "bg-primary absolute inset-y-0 left-1/2 block w-0.5 -translate-x-1/2" }
            span { class: "bg-card hairline-ring ring-foreground/15 absolute top-1/2 left-1/2 block size-4 -translate-x-1/2 -translate-y-1/2 rounded-full shadow-[0_1px_3px_rgb(0_0_0/0.18)]" }
        }
    }
}

fn cursor_thumb() -> Element {
    rsx! {
        div { class: "relative h-20 w-32",
            span { class: "bg-card hairline-ring ring-foreground/12 shadow-[0_1px_2px_rgb(0_0_0/0.05)] absolute inset-x-5 inset-y-2 flex -rotate-3 flex-col gap-1.5 rounded-lg p-3",
                StrongLine { class: "w-10" }
                Line { class: "w-14" }
            }
            span { class: "bg-foreground absolute right-5 bottom-1 block size-5 [clip-path:polygon(0_0,100%_38%,52%_52%,38%_100%)]" }
            span { class: "bg-primary absolute right-0 -bottom-2 block h-3.5 w-7 rounded-full" }
        }
    }
}

fn device_thumb() -> Element {
    rsx! {
        div { class: "relative h-24 w-36",
            span { class: "bg-card hairline-ring ring-foreground/12 shadow-[0_1px_2px_rgb(0_0_0/0.05)] absolute top-1 right-0 bottom-3 left-5 flex flex-col overflow-hidden rounded-lg",
                span { class: "bg-foreground/[0.06] flex h-4 items-center gap-1 px-1.5",
                    span { class: "bg-foreground/20 block size-1.5 rounded-full" }
                    span { class: "bg-foreground/20 block size-1.5 rounded-full" }
                    span { class: "bg-foreground/20 block size-1.5 rounded-full" }
                }
                span { class: "flex flex-col gap-1.5 p-3 ps-8",
                    StrongLine { class: "w-10" }
                    Line { class: "w-16" }
                }
            }
            span { class: "bg-card ring-foreground/25 absolute bottom-0 left-0 flex h-20 w-10 flex-col items-center gap-1.5 rounded-[10px] pt-1.5 shadow-[0_1px_3px_rgb(0_0_0/0.14)] ring-2",
                span { class: "bg-foreground/25 block h-1 w-3.5 rounded-full" }
                span { class: "bg-primary/25 block h-7 w-7 rounded-md" }
                Line { class: "w-6" }
            }
        }
    }
}

fn transition_thumb() -> Element {
    rsx! {
        div { class: "flex w-36 flex-col items-center gap-2.5",
            div { class: "relative h-16 w-full",
                span { class: "bg-card hairline-ring ring-foreground/12 absolute inset-y-0 left-0 block w-20 -rotate-2 rounded-lg opacity-50" }
                span { class: "bg-card hairline-ring ring-foreground/12 shadow-[0_1px_2px_rgb(0_0_0/0.05)] absolute inset-y-0 right-0 flex w-24 flex-col gap-1.5 rounded-lg p-3",
                    StrongLine { class: "w-10" }
                    Line { class: "w-16" }
                    Line { class: "w-12" }
                }
            }
            div { class: "flex items-center gap-1",
                span { class: "bg-foreground/15 block size-1.5 rounded-full" }
                span { class: "bg-primary block h-1.5 w-4 rounded-full" }
                span { class: "bg-foreground/15 block size-1.5 rounded-full" }
            }
        }
    }
}

fn thumbnail_of(slug: &str) -> Option<fn() -> Element> {
    let thumbnail = match slug {
        "ai-studio" => ai_studio_thumb,
        "assistant" => assistant_thumb,
        "audio-player" => audio_player_thumb,
        "auth-kit" => auth_kit_thumb,
        "avatar-generator" => avatar_generator_thumb,
        "carousel" => carousel_thumb,
        "cascader" => cascader_thumb,
        "color-picker" => color_picker_thumb,
        "command-palette" => command_palette_thumb,
        "context-menu" => context_menu_thumb,
        "crypto" => crypto_thumb,
        "data-grid" => data_grid_thumb,
        "diff-viewer" => diff_viewer_thumb,
        "dock" => dock_thumb,
        "drawer" => drawer_thumb,
        "editor" => editor_thumb,
        "emoji-picker" => emoji_picker_thumb,
        "gantt" => gantt_thumb,
        "kanban" => kanban_thumb,
        "menubar" => menubar_thumb,
        "notes" => notes_thumb,
        "number-field" => number_field_thumb,
        "payment" => payment_thumb,
        "phone-input" => phone_input_thumb,
        "query-builder" => query_builder_thumb,
        "questionnaire" => questionnaire_thumb,
        "rating" => rating_thumb,
        "resizable" => resizable_thumb,
        "scrollspy" => scrollspy_thumb,
        "sidebar" => sidebar_thumb,
        "signature" => signature_thumb,
        "sortable" => sortable_thumb,
        "tags-input" => tags_input_thumb,
        "time-picker" => time_picker_thumb,
        "tour" => tour_thumb,
        "trace" => trace_thumb,
        "trading" => trading_thumb,
        "user-menu" => user_menu_thumb,
        "video-player" => video_player_thumb,
        "workspace-switcher" => workspace_switcher_thumb,
        "accordion" => accordion_thumb,
        "activity" => activity_thumb,
        "agent" => agent_thumb,
        "alert" => alert_thumb,
        "answer" => answer_thumb,
        "aside" => aside_thumb,
        "avatar" => avatar_thumb,
        "background" => background_thumb,
        "badge" => badge_thumb,
        "banner" => banner_thumb,
        "breadcrumb" => breadcrumb_thumb,
        "button" => button_thumb,
        "calendar-date-picker" => date_picker_thumb,
        "card" => card_thumb,
        "chart" => chart_thumb,
        "checkbox" => checkbox_thumb,
        "comment" => comment_thumb,
        "dialog" => dialog_thumb,
        "dropdown" => dropdown_thumb,
        "effect" => effect_thumb,
        "event-calendar" => event_calendar_thumb,
        "file-upload" => file_upload_thumb,
        "illustration" => illustration_thumb,
        "image-cropper" => image_cropper_thumb,
        "input" => input_thumb,
        "loading" => loading_thumb,
        "modal" => modal_thumb,
        "navbar" => navbar_thumb,
        "notification" => notification_thumb,
        "pagination" => pagination_thumb,
        "popover" => popover_thumb,
        "prompt" => prompt_thumb,
        "radio" => radio_thumb,
        "review" => review_thumb,
        "run" => run_thumb,
        "select" => select_thumb,
        "slider" => slider_thumb,
        "stepper" => stepper_thumb,
        "subtask" => subtask_thumb,
        "switch" => switch_thumb,
        "table" => table_thumb,
        "tabs" => tabs_thumb,
        "teams" => teams_thumb,
        "text-effect" => text_effect_thumb,
        "textarea" => textarea_thumb,
        "timeline" => timeline_thumb,
        "tooltip" => tooltip_thumb,
        "tree" => tree_thumb,
        "voice" => voice_thumb,
        "border" => border_thumb,
        "number" => number_thumb,
        "scroll" => scroll_thumb,
        "marquee" => marquee_thumb,
        "image" => image_thumb,
        "cursor" => cursor_thumb,
        "device" => device_thumb,
        "transition" => transition_thumb,
        _ => return None,
    };
    Some(thumbnail)
}

#[component]
pub fn CategoryThumbnail(slug: &'static str) -> Element {
    let thumbnail = thumbnail_of(slug);
    let thumbnail = thumbnail.map(|draw| draw());
    rsx! {
        div {
            "aria-hidden": "true",
            class: "flex h-44 items-center justify-center overflow-hidden",
            {thumbnail}
        }
    }
}
