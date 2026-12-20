//! The drawing that stands for a category on the catalogue's first page, as
//! `app/components/_catalog/category-thumbnail.tsx` draws it: a small, still
//! picture of the kind of component, made of the theme's own surfaces.

use std::ops::RangeInclusive;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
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
fn Line(class: &'static str) -> impl IntoView {
    view! {
        <span class=cn(&[LINE, class])></span>
    }
}

#[component]
fn StrongLine(class: &'static str) -> impl IntoView {
    view! {
        <span class=cn(&[STRONG_LINE, class])></span>
    }
}

#[component]
fn Orb(color: &'static str) -> impl IntoView {
    let orb_style = format!("--orb:{color}");
    view! {
        <span class=MINI_ORB style=orb_style></span>
    }
}

#[component]
fn MiniChip(color: &'static str, class: &'static str) -> impl IntoView {
    let chip_style = format!("--chip:{color}");
    view! {
        <span class=cn(&["chip-3d block h-3.5 rounded-[4px]", class]) style=chip_style></span>
    }
}

#[component]
fn MiniCheck(checked: bool) -> impl IntoView {
    if checked {
        return view! {
            <span class="bg-primary text-primary-foreground flex size-3.5 items-center justify-center rounded-[4px] [&_svg]:size-2.5">
                <CheckIcon stroke_width=3.0 />
            </span>
        }
        .into_any();
    }
    view! {
        <span class="bg-card hairline-ring ring-foreground/25 block size-3.5 rounded-[4px]"></span>
    }
    .into_any()
}

fn series_style(series: u8) -> String {
    format!("--chip:var(--series-{series})")
}

fn series_fill(series: u8) -> String {
    format!("background-color:var(--series-{series})")
}

#[component]
fn SeriesDot(series: u8) -> impl IntoView {
    view! {
        <span class="chip-3d block size-2.5 shrink-0 rounded-full" style=series_style(series)></span>
    }
}

#[component]
fn CitationMark(label: &'static str) -> impl IntoView {
    view! {
        <span class="bg-primary/15 text-primary-ink flex h-3 min-w-3 items-center justify-center rounded-[3px] px-0.5 text-[7px] font-semibold">
            {label}
        </span>
    }
}

#[component]
fn RunMark(is_running: bool) -> impl IntoView {
    if is_running {
        return view! {
            <span class="border-foreground/20 border-t-primary block size-3 shrink-0 rounded-full border-[1.5px]"></span>
        }
        .into_any();
    }
    view! {
        <Orb color="var(--success)" />
    }
    .into_any()
}

fn button_thumb() -> AnyView {
    view! {
        <div class="flex items-center gap-2">
            <span class=cn(&[PRIMARY_PILL, "w-16"])></span>
            <span class=cn(&[OUTLINE_PILL, "w-14"])></span>
            <span class=ICON_CIRCLE>
                <SearchIcon />
            </span>
        </div>
    }
    .into_any()
}

fn dropdown_thumb() -> AnyView {
    view! {
        <div class="flex flex-col items-start gap-1.5">
            <span class=cn(&[OUTLINE_PILL, "w-16"])></span>
            <div class=cn(&[RAISED, "flex w-32 flex-col gap-1 p-1"])>
                <div class="bg-foreground/5 flex h-4 items-center gap-1.5 rounded-[4px] px-1.5">
                    <Line class="w-14" />
                    <span class="chip-3d ms-auto block size-2.5 rounded-full [--chip:var(--primary)]"></span>
                </div>
                <div class="flex h-4 items-center px-1.5">
                    <Line class="w-16" />
                </div>
                <div class="flex h-4 items-center px-1.5">
                    <span class="bg-destructive/30 block h-1.5 w-12 rounded-full"></span>
                </div>
            </div>
        </div>
    }
    .into_any()
}

fn input_thumb() -> AnyView {
    view! {
        <div class="flex w-36 flex-col gap-1.5">
            <StrongLine class="w-10" />
            <div class=FIELD>
                <SearchIcon />
                <Line class="w-16" />
            </div>
            <Line class="w-24" />
        </div>
    }
    .into_any()
}

fn textarea_thumb() -> AnyView {
    view! {
        <div class="flex w-36 flex-col gap-1.5">
            <div class=cn(&[FIELD, "h-14 flex-col items-start gap-1.5 py-2"])>
                <Line class="w-24" />
                <Line class="w-20" />
                <Line class="w-12" />
            </div>
            <span class="text-muted-foreground self-end text-[8px] tabular-nums">
                "42/180"
            </span>
        </div>
    }
    .into_any()
}

fn select_thumb() -> AnyView {
    view! {
        <div class="flex w-32 flex-col gap-1.5">
            <div class=FIELD>
                <StrongLine class="w-14" />
                <ChevronsUpDownIcon class="ms-auto" />
            </div>
            <div class=cn(&[RAISED, "flex flex-col gap-1 p-1"])>
                <div class="flex h-4 items-center px-1.5">
                    <Line class="w-12" />
                </div>
                <div class="bg-foreground/5 flex h-4 items-center rounded-[4px] px-1.5">
                    <Line class="w-16" />
                </div>
            </div>
        </div>
    }
    .into_any()
}

fn checkbox_thumb() -> AnyView {
    view! {
        <div class="flex flex-col gap-2">
            <div class="flex items-center gap-2">
                <MiniCheck checked=true />
                <Line class="w-20" />
            </div>
            <div class="flex items-center gap-2">
                <MiniCheck checked=true />
                <Line class="w-16" />
            </div>
            <div class="flex items-center gap-2">
                <MiniCheck checked=false />
                <Line class="w-24" />
            </div>
        </div>
    }
    .into_any()
}

fn radio_thumb() -> AnyView {
    view! {
        <div class="flex flex-col gap-2">
            <div class="flex items-center gap-2">
                <span class="bg-primary flex size-3.5 items-center justify-center rounded-full">
                    <span class="block size-1.5 rounded-full bg-white"></span>
                </span>
                <Line class="w-20" />
            </div>
            <div class="flex items-center gap-2">
                <span class="bg-card hairline-ring ring-foreground/25 block size-3.5 rounded-full"></span>
                <Line class="w-16" />
            </div>
            <div class="flex items-center gap-2">
                <span class="bg-card hairline-ring ring-foreground/25 block size-3.5 rounded-full"></span>
                <Line class="w-24" />
            </div>
        </div>
    }
    .into_any()
}

fn switch_thumb() -> AnyView {
    view! {
        <div class="flex flex-col gap-2.5">
            <div class="flex items-center gap-2">
                <span class="bg-primary flex h-4 w-7 items-center justify-end rounded-full p-0.5">
                    <span class="block size-3 rounded-full bg-white shadow-sm"></span>
                </span>
                <Line class="w-16" />
            </div>
            <div class="flex items-center gap-2">
                <span class="bg-foreground/15 flex h-4 w-7 items-center rounded-full p-0.5">
                    <span class="block size-3 rounded-full bg-white shadow-sm"></span>
                </span>
                <Line class="w-20" />
            </div>
        </div>
    }
    .into_any()
}

fn slider_thumb() -> AnyView {
    view! {
        <div class="flex w-36 items-center gap-2">
            <div class="bg-foreground/10 relative h-1 flex-1 rounded-full">
                <span class="bg-primary absolute inset-y-0 left-0 w-3/5 rounded-full"></span>
                <span class="hairline-ring ring-foreground/15 absolute top-1/2 left-3/5 block size-3.5 -translate-x-1/2 -translate-y-1/2 rounded-full bg-white shadow-[0_1px_3px_rgb(0_0_0/0.18)]"></span>
            </div>
            <span class="keycap-3d text-muted-foreground flex h-4 items-center rounded-[4px] px-1 text-[8px] font-medium tabular-nums">
                "60"
            </span>
        </div>
    }
    .into_any()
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

fn day_view(day: u8) -> impl IntoView {
    view! {
        <span class=cn(&["block size-2.5 rounded-[3px]", calendar_day_class(day)])></span>
    }
}

fn date_picker_thumb() -> AnyView {
    view! {
        <div class=cn(&[RAISED, "flex flex-col gap-1.5 p-2"])>
            <div class="text-muted-foreground flex items-center justify-between [&_svg]:size-2.5">
                <ChevronLeftIcon />
                <StrongLine class="w-10" />
                <ChevronRightIcon />
            </div>
            <div class="grid grid-cols-7 gap-1">
                {CALENDAR_DAYS.map(day_view).collect_view()}
            </div>
        </div>
    }
    .into_any()
}

fn file_upload_thumb() -> AnyView {
    view! {
        <div class="hairline-border border-foreground/25 flex h-20 w-36 flex-col items-center justify-center gap-1.5 rounded-lg border-dashed">
            <span class=ICON_CIRCLE>
                <UploadIcon />
            </span>
            <Line class="w-16" />
        </div>
    }
    .into_any()
}

fn image_cropper_thumb() -> AnyView {
    view! {
        <div class="bg-primary/15 relative h-20 w-32 overflow-hidden rounded-lg">
            <span class="bg-warning/60 absolute top-3 right-5 size-4 rounded-full"></span>
            <span class="bg-primary/45 absolute -bottom-6 -left-4 h-14 w-24 rounded-[50%]"></span>
            <span class="bg-primary/30 absolute -right-6 -bottom-8 h-14 w-24 rounded-[50%]"></span>
            <span class="absolute inset-x-7 inset-y-3 rounded-[3px] border-2 border-white shadow-[0_0_0_999px_rgb(0_0_0/0.3)]"></span>
        </div>
    }
    .into_any()
}

fn dialog_thumb() -> AnyView {
    view! {
        <div class="bg-foreground/[0.06] flex h-24 w-40 items-center justify-center rounded-lg">
            <div class=cn(&[RAISED, "flex w-28 flex-col gap-1.5 rounded-xl p-2.5"])>
                <StrongLine class="w-14" />
                <Line class="w-20" />
                <div class="mt-1 flex justify-end gap-1">
                    <span class=cn(&[OUTLINE_PILL, "h-3.5 w-8"])></span>
                    <span class=cn(&[PRIMARY_PILL, "h-3.5 w-9"])></span>
                </div>
            </div>
        </div>
    }
    .into_any()
}

fn popover_thumb() -> AnyView {
    view! {
        <div class="flex flex-col items-center gap-1.5">
            <div class=cn(&[RAISED, "flex w-28 flex-col gap-1.5 rounded-xl p-2.5"])>
                <StrongLine class="w-12" />
                <Line class="w-20" />
                <div class=cn(&[FIELD, "h-4"])>
                    <Line class="w-10" />
                </div>
            </div>
            <span class=cn(&[OUTLINE_PILL, "w-14"])></span>
        </div>
    }
    .into_any()
}

fn tooltip_thumb() -> AnyView {
    view! {
        <div class="flex flex-col items-center gap-1.5">
            <span class="from-popover hairline-ring ring-border flex h-5 items-center rounded-md bg-linear-to-b to-[color-mix(in_oklab,var(--popover),var(--primary)_9%)] px-2 shadow-md shadow-black/6">
                <Line class="w-14" />
            </span>
            <span class=ICON_CIRCLE>
                <SearchIcon />
            </span>
        </div>
    }
    .into_any()
}

fn navbar_thumb() -> AnyView {
    view! {
        <div class="bg-card hairline-ring ring-border flex w-44 items-center gap-2 rounded-lg px-2 py-1.5">
            <span class="gem-plate block size-3.5 rounded-[4px] [--gem:var(--primary)]"></span>
            <span class="bg-foreground/5 flex h-3.5 items-center rounded-[4px] px-1">
                <Line class="w-6" />
            </span>
            <Line class="w-6" />
            <Line class="w-6" />
            <span class=cn(&[PRIMARY_PILL, "ms-auto h-3.5 w-9"])></span>
        </div>
    }
    .into_any()
}

fn breadcrumb_thumb() -> AnyView {
    view! {
        <div class="text-muted-foreground/60 flex items-center gap-1.5 [&_svg]:size-2.5">
            <Line class="w-8" />
            <ChevronRightIcon />
            <Line class="w-10" />
            <ChevronRightIcon />
            <StrongLine class="w-12" />
        </div>
    }
    .into_any()
}

fn pagination_thumb() -> AnyView {
    view! {
        <div class="text-muted-foreground flex items-center gap-1 text-[8px] font-medium tabular-nums">
            <span class="flex size-5 items-center justify-center [&_svg]:size-3">
                <ChevronLeftIcon />
            </span>
            <span class="flex size-5 items-center justify-center">
                "1"
            </span>
            <span class="bg-card text-foreground hairline-ring ring-foreground/15 flex size-5 items-center justify-center rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.05)]">
                "2"
            </span>
            <span class="flex size-5 items-center justify-center">
                "3"
            </span>
            <span class="flex size-5 items-center justify-center [&_svg]:size-3">
                <ChevronRightIcon />
            </span>
        </div>
    }
    .into_any()
}

fn tabs_thumb() -> AnyView {
    view! {
        <div class="flex flex-col items-start gap-3">
            <div class="bg-foreground/[0.05] flex items-center gap-0.5 rounded-md p-0.5">
                <span class="bg-card hairline-ring ring-foreground/10 flex h-4 w-10 items-center justify-center rounded-[4px] shadow-[0_1px_2px_rgb(0_0_0/0.08)]">
                    <StrongLine class="w-6" />
                </span>
                <span class="flex h-4 w-10 items-center justify-center">
                    <Line class="w-6" />
                </span>
                <span class="flex h-4 w-10 items-center justify-center">
                    <Line class="w-6" />
                </span>
            </div>
            <div class="relative flex gap-3 pb-1.5">
                <StrongLine class="w-8" />
                <Line class="w-8" />
                <Line class="w-8" />
                <span class="bg-primary absolute bottom-0 left-0 block h-0.5 w-8 rounded-full"></span>
            </div>
        </div>
    }
    .into_any()
}

fn stepper_thumb() -> AnyView {
    view! {
        <div class="flex w-40 items-center">
            <span class="bg-primary text-primary-foreground flex size-4 items-center justify-center rounded-full [&_svg]:size-2.5">
                <CheckIcon stroke_width=3.0 />
            </span>
            <span class="bg-primary mx-1 block h-0.5 flex-1 rounded-full"></span>
            <span class="bg-primary text-primary-foreground flex size-4 items-center justify-center rounded-full text-[8px] font-medium">
                "2"
            </span>
            <span class="bg-foreground/10 mx-1 block h-0.5 flex-1 rounded-full"></span>
            <span class="bg-foreground/[0.07] text-muted-foreground flex size-4 items-center justify-center rounded-full text-[8px] font-medium">
                "3"
            </span>
        </div>
    }
    .into_any()
}

const TABLE_STATUSES: [&str; 4] = [
    "var(--success)",
    "var(--warning)",
    "var(--info)",
    "var(--success)",
];

fn table_row(color: &'static str) -> impl IntoView {
    view! {
        <div class="flex h-4 items-center gap-2">
            <Line class="w-14" />
            <MiniChip color=color class="ms-auto w-7" />
        </div>
    }
}

fn table_thumb() -> AnyView {
    view! {
        <div class="bg-card hairline-ring ring-border hairline-divide-y divide-border flex w-44 flex-col rounded-lg px-2 py-1">
            <div class="flex h-4 items-center gap-2">
                <Line class="bg-foreground/15 w-10" />
                <Line class="bg-foreground/15 ms-auto w-6" />
            </div>
            {TABLE_STATUSES.into_iter().map(table_row).collect_view()}
        </div>
    }
    .into_any()
}

fn tree_thumb() -> AnyView {
    view! {
        <div class="text-muted-foreground flex flex-col gap-1.5 [&_svg]:size-3">
            <div class="flex items-center gap-1">
                <ChevronDownIcon />
                <FolderIcon />
                <StrongLine class="w-14" />
            </div>
            <div class="flex items-center gap-1 ps-4">
                <ChevronDownIcon />
                <FolderIcon />
                <Line class="w-12" />
            </div>
            <div class="bg-primary/[0.08] flex items-center gap-1 rounded-[4px] py-0.5 ps-11 pe-1">
                <Line class="w-12" />
            </div>
            <div class="flex items-center gap-1 ps-11">
                <Line class="w-16" />
            </div>
        </div>
    }
    .into_any()
}

/// The width of each step's line, with the border of its dot.
const TIMELINE_STEPS: [(&str, &str); 3] = [
    ("w-20", "border-primary"),
    ("w-16", "border-primary"),
    ("w-24", "border-primary/25"),
];

fn timeline_step((width, border): (&'static str, &'static str)) -> impl IntoView {
    view! {
        <div class="relative flex flex-col gap-1">
            <span class=cn(&["bg-card absolute top-0 -left-[18px] block size-2.5 rounded-full border-2", border])></span>
            <StrongLine class="w-10" />
            <Line class=width />
        </div>
    }
}

fn timeline_thumb() -> AnyView {
    view! {
        <div class="relative flex flex-col gap-3 ps-5">
            <span class="bg-primary/15 absolute top-1 bottom-1 left-1.5 block w-0.5 rounded-full"></span>
            <span class="bg-primary absolute top-1 left-1.5 block h-6 w-0.5 rounded-full"></span>
            {TIMELINE_STEPS.into_iter().map(timeline_step).collect_view()}
        </div>
    }
    .into_any()
}

fn accordion_thumb() -> AnyView {
    view! {
        <div class="hairline-divide-y divide-border text-muted-foreground flex w-40 flex-col [&_svg]:size-3">
            <div class="flex h-5 items-center">
                <StrongLine class="w-20" />
                <ChevronDownIcon class="ms-auto" />
            </div>
            <div class="flex flex-col gap-1 py-1.5">
                <div class="flex items-center">
                    <StrongLine class="w-24" />
                    <ChevronDownIcon class="ms-auto rotate-180" />
                </div>
                <Line class="w-32" />
                <Line class="w-20" />
            </div>
            <div class="flex h-5 items-center">
                <StrongLine class="w-16" />
                <ChevronDownIcon class="ms-auto" />
            </div>
        </div>
    }
    .into_any()
}

const AVATAR_TINTS: [&str; 3] = [
    "bg-[color-mix(in_oklab,var(--primary)_25%,var(--muted))]",
    "bg-[color-mix(in_oklab,var(--success)_25%,var(--muted))]",
    "bg-[color-mix(in_oklab,var(--warning)_30%,var(--muted))]",
];

fn avatar_view(tint: &'static str) -> impl IntoView {
    view! {
        <span class=cn(&["ring-card block size-7 rounded-full ring-2", tint])></span>
    }
}

fn avatar_thumb() -> AnyView {
    view! {
        <div class="flex -space-x-1.5">
            {AVATAR_TINTS.into_iter().map(avatar_view).collect_view()}
            <span class="bg-muted text-muted-foreground ring-card flex size-7 items-center justify-center rounded-full text-[8px] font-medium ring-2">
                "+3"
            </span>
        </div>
    }
    .into_any()
}

fn badge_thumb() -> AnyView {
    view! {
        <div class="grid grid-cols-3 gap-1.5">
            <MiniChip color="var(--primary)" class="w-9" />
            <MiniChip color="var(--success)" class="w-9" />
            <MiniChip color="var(--warning)" class="w-9" />
            <MiniChip color="var(--info)" class="w-9" />
            <MiniChip color="var(--destructive)" class="w-9" />
            <MiniChip color="var(--muted-foreground)" class="w-9" />
        </div>
    }
    .into_any()
}

fn event_calendar_thumb() -> AnyView {
    view! {
        <div class="bg-card hairline-ring ring-border grid w-44 grid-cols-5 gap-1 rounded-lg p-1.5">
            <MiniChip color="var(--primary)" class="col-span-2 h-4" />
            <span></span>
            <MiniChip color="var(--success)" class="col-span-2 h-4" />
            <span></span>
            <MiniChip color="var(--warning)" class="col-span-3 h-4" />
            <span></span>
            <MiniChip color="var(--info)" class="h-4" />
            <span></span>
            <span></span>
            <MiniChip color="var(--primary)" class="col-span-2 h-4" />
        </div>
    }
    .into_any()
}

fn alert_thumb() -> AnyView {
    view! {
        <div class="bg-card hairline-ring ring-border flex w-40 items-center gap-2 rounded-lg p-2">
            <Orb color="var(--success)" />
            <div class="flex flex-1 flex-col gap-1">
                <StrongLine class="w-14" />
                <Line class="w-20" />
            </div>
        </div>
    }
    .into_any()
}

fn banner_thumb() -> AnyView {
    view! {
        <div class="surface-brand text-muted-foreground flex w-44 items-center gap-2 rounded-lg px-2 py-1.5 [&_svg]:size-2.5">
            <StrongLine class="w-20" />
            <span class=cn(&[PRIMARY_PILL, "ms-auto h-3.5 w-9"])></span>
            <XIcon />
        </div>
    }
    .into_any()
}

fn notification_thumb() -> AnyView {
    view! {
        <div class="relative h-16 w-40">
            <div class=cn(&[RAISED, "absolute inset-x-3 top-0 h-10 rounded-xl opacity-60"])></div>
            <div class=cn(&[RAISED, "absolute inset-x-0 top-3 flex items-center gap-2 rounded-xl p-2"])>
                <Orb color="var(--info)" />
                <div class="flex flex-1 flex-col gap-1">
                    <StrongLine class="w-14" />
                    <Line class="w-20" />
                </div>
            </div>
        </div>
    }
    .into_any()
}

fn activity_thumb() -> AnyView {
    view! {
        <div class="flex w-44 flex-col gap-2.5">
            <div class="flex items-center gap-2">
                <span class=AVATAR_DOT></span>
                <StrongLine class="w-10" />
                <Line class="w-16" />
            </div>
            <div class="flex items-center gap-2">
                <span class=AVATAR_DOT></span>
                <span class="bg-foreground/10 block h-3.5 w-9 rounded-[4px]"></span>
                <ChevronRightIcon class="text-muted-foreground size-2.5" />
                <MiniChip color="var(--primary)" class="w-9" />
            </div>
            <div class="flex items-center gap-2">
                <span class=AVATAR_DOT></span>
                <StrongLine class="w-12" />
                <Line class="w-12" />
            </div>
        </div>
    }
    .into_any()
}

fn subtask_thumb() -> AnyView {
    view! {
        <div class="flex w-40 flex-col gap-2.5">
            <div class="flex items-center gap-2">
                <span class="border-primary border-e-foreground/15 border-b-foreground/15 block size-4 rounded-full border-2"></span>
                <StrongLine class="w-8" />
            </div>
            <div class="flex flex-col gap-2">
                <div class="flex items-center gap-2">
                    <MiniCheck checked=true />
                    <span class="bg-foreground/25 block h-px w-20"></span>
                </div>
                <div class="flex items-center gap-2">
                    <MiniCheck checked=true />
                    <span class="bg-foreground/25 block h-px w-16"></span>
                </div>
                <div class="flex items-center gap-2">
                    <MiniCheck checked=false />
                    <Line class="w-24" />
                </div>
                <div class="flex items-center gap-2">
                    <MiniCheck checked=false />
                    <Line class="w-14" />
                </div>
            </div>
        </div>
    }
    .into_any()
}

fn comment_thumb() -> AnyView {
    view! {
        <div class="flex w-44 flex-col gap-2">
            <div class="flex gap-2">
                <span class=AVATAR_DOT></span>
                <div class="flex flex-1 flex-col gap-1.5">
                    <StrongLine class="w-14" />
                    <div class="flex items-center gap-1">
                        <Line class="w-8" />
                        <span class="bg-primary/15 block h-2.5 w-9 rounded-[3px]"></span>
                        <Line class="w-10" />
                    </div>
                    <div class="flex items-center gap-1">
                        <span class="bg-primary/15 ring-primary/30 block h-3.5 w-7 rounded-full ring-1"></span>
                        <span class=cn(&[OUTLINE_PILL, "h-3.5 w-5"])></span>
                    </div>
                </div>
            </div>
            <div class="ms-6 flex items-center gap-2">
                <span class="keycap-3d block size-3 shrink-0 rounded-full"></span>
                <Line class="w-20" />
            </div>
        </div>
    }
    .into_any()
}

fn teams_thumb() -> AnyView {
    view! {
        <div class="flex w-44 flex-col gap-3">
            <div class="flex items-center gap-2">
                <MeshTile seed="Design system" color="var(--primary)" class="size-6 rounded-md" />
                <div class="flex flex-col gap-1">
                    <StrongLine class="w-16" />
                    <Line class="w-10" />
                </div>
            </div>
            <div class="flex items-center">
                <span class="keycap-3d ring-card block size-5 rounded-full ring-2"></span>
                <span class="keycap-3d ring-card relative -ms-1.5 block size-5 rounded-full ring-2">
                    <span class="chip-3d ring-card absolute -end-0.5 -bottom-0.5 block size-2 rounded-full ring-1" style="--chip:var(--success)"></span>
                </span>
                <span class="keycap-3d ring-card -ms-1.5 block size-5 rounded-full ring-2"></span>
                <Line class="ms-2 w-8" />
            </div>
        </div>
    }
    .into_any()
}

fn modal_thumb() -> AnyView {
    view! {
        <div class=cn(&[RAISED, "flex w-44 flex-col gap-2.5 rounded-xl p-2.5"])>
            <StrongLine class="w-16" />
            <div class="flex items-center gap-1.5">
                <div class=cn(&[FIELD, "flex-1 gap-1"])>
                    <MiniChip color="var(--primary)" class="w-6" />
                    <MiniChip color="var(--warning)" class="w-6" />
                    <MiniChip color="var(--info)" class="w-5" />
                </div>
                <span class=cn(&[PRIMARY_PILL, "w-9"])></span>
            </div>
            <div class="flex items-center gap-2">
                <span class="keycap-3d block size-4 rounded-full"></span>
                <Line class="w-16" />
            </div>
            <div class="flex items-center gap-2">
                <span class="border-foreground/25 block size-4 rounded-full border border-dashed"></span>
                <Line class="w-12" />
            </div>
        </div>
    }
    .into_any()
}

fn aside_thumb() -> AnyView {
    view! {
        <div class="bg-card hairline-ring ring-foreground/10 relative flex h-24 w-44 overflow-hidden rounded-lg">
            <div class="flex flex-1 flex-col gap-1.5 p-2">
                <Line class="w-14" />
                <Line class="w-10" />
                <Line class="w-12" />
            </div>
            <div class=cn(&[RAISED, "my-1 me-1 flex w-24 flex-col gap-2 rounded-md p-2"])>
                <StrongLine class="w-14" />
                <div class="flex items-center justify-between">
                    <Line class="w-6" />
                    <Line class="w-8" />
                </div>
                <div class="flex items-center justify-between">
                    <Line class="w-7" />
                    <MiniChip color="var(--primary)" class="w-8" />
                </div>
                <div class="flex items-center justify-between">
                    <Line class="w-5" />
                    <Line class="w-9" />
                </div>
            </div>
        </div>
    }
    .into_any()
}

fn prompt_thumb() -> AnyView {
    view! {
        <div class="bg-card hairline-ring ring-foreground/12 flex w-44 flex-col gap-3 rounded-xl p-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.05)]">
            <div class="flex flex-col gap-1.5">
                <StrongLine class="w-28" />
                <Line class="w-20" />
            </div>
            <div class="flex items-center gap-1.5">
                <span class=cn(&[OUTLINE_PILL, "h-4 w-12"])></span>
                <span class=cn(&[OUTLINE_PILL, "h-4 w-8"])></span>
                <span class="bg-foreground ms-auto block size-5 rounded-full"></span>
            </div>
        </div>
    }
    .into_any()
}

fn answer_thumb() -> AnyView {
    view! {
        <div class="flex w-44 flex-col gap-2">
            <div class="flex items-center gap-1">
                <Line class="w-24" />
                <CitationMark label="1" />
            </div>
            <div class="flex items-center gap-1">
                <Line class="w-16" />
                <CitationMark label="2" />
                <Line class="w-10" />
            </div>
            <Line class="w-28" />
            <div class="mt-1 flex items-center gap-1.5">
                <span class=cn(&[OUTLINE_PILL, "h-4 w-14"])></span>
                <span class=cn(&[OUTLINE_PILL, "h-4 w-12"])></span>
            </div>
        </div>
    }
    .into_any()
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

fn lane_row(lane: Lane) -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <SeriesDot series=lane.series />
            <div class="bg-foreground/[0.05] flex h-3 flex-1 items-center rounded-full">
                <span class=cn(&["block h-3 rounded-full opacity-80", lane.start, lane.width]) style=series_fill(lane.series)></span>
            </div>
        </div>
    }
}

fn agent_thumb() -> AnyView {
    view! {
        <div class="flex w-44 flex-col gap-2.5">
            {LANES.into_iter().map(lane_row).collect_view()}
        </div>
    }
    .into_any()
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

fn run_row(row: RunRow) -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <RunMark is_running=row.is_running />
            <Line class=row.width />
            <span class="text-muted-foreground ms-auto text-[8px] tabular-nums">
                "1.2s"
            </span>
        </div>
    }
}

fn run_thumb() -> AnyView {
    view! {
        <div class="flex w-44 flex-col gap-2">
            {RUN_ROWS.into_iter().map(run_row).collect_view()}
        </div>
    }
    .into_any()
}

fn review_thumb() -> AnyView {
    view! {
        <div class=cn(&[RAISED, "flex w-44 flex-col gap-2.5 rounded-xl p-2.5"])>
            <div class="bg-foreground/[0.04] flex h-5 items-center rounded-md px-1.5">
                <span class="text-muted-foreground font-mono text-[7px]">
                    "rm -rf ./cache"
                </span>
            </div>
            <div class="flex items-center gap-1.5">
                <MiniChip color="var(--warning)" class="w-8" />
                <span class=cn(&[OUTLINE_PILL, "ms-auto h-4 w-9"])></span>
                <span class=cn(&[PRIMARY_PILL, "h-4 w-10"])></span>
            </div>
        </div>
    }
    .into_any()
}

const VOICE_BARS: [&str; 7] = ["h-2", "h-4", "h-6", "h-3", "h-5", "h-2", "h-4"];

fn voice_bar(height: &'static str) -> impl IntoView {
    view! {
        <span class=cn(&["bg-foreground/30 block w-1 rounded-full", height])></span>
    }
}

fn voice_thumb() -> AnyView {
    view! {
        <div class="flex items-center gap-4">
            <span class="bg-card hairline-ring ring-foreground/15 flex size-12 items-center justify-center rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.05)]">
                <span class="bg-primary/80 block size-6 rounded-full"></span>
            </span>
            <div class="flex items-center gap-0.5">
                {VOICE_BARS.into_iter().map(voice_bar).collect_view()}
            </div>
        </div>
    }
    .into_any()
}

fn card_thumb() -> AnyView {
    view! {
        <div class="relative h-20 w-36">
            <span class="bg-card hairline-ring ring-foreground/10 absolute inset-x-6 top-0 block h-14 rounded-lg"></span>
            <span class="bg-card hairline-ring ring-foreground/12 absolute inset-x-3 top-2 block h-14 rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.05)]"></span>
            <span class="bg-card hairline-ring ring-foreground/12 absolute inset-x-0 top-4 flex h-14 items-center gap-2 rounded-lg px-3 shadow-[0_1px_2px_rgb(0_0_0/0.05)]">
                <Avatar seed="Ines Laurent" class="size-7" />
                <span class="flex flex-col gap-1.5">
                    <StrongLine class="w-14" />
                    <Line class="w-9" />
                </span>
            </span>
        </div>
    }
    .into_any()
}

const CHART_BARS: [&str; 7] = ["h-5", "h-8", "h-6", "h-10", "h-7", "h-12", "h-9"];

fn chart_bar(height: &'static str) -> impl IntoView {
    view! {
        <span class=cn(&["bg-primary/80 block flex-1 rounded-t-[3px]", height])></span>
    }
}

fn chart_thumb() -> AnyView {
    view! {
        <div class="relative flex h-16 w-44 items-end gap-1.5">
            {CHART_BARS.into_iter().map(chart_bar).collect_view()}
            <span class="border-foreground/30 absolute inset-x-0 bottom-7 border-t border-dashed"></span>
        </div>
    }
    .into_any()
}

fn background_thumb() -> AnyView {
    view! {
        <div class="relative h-20 w-44 overflow-hidden rounded-lg [mask-image:radial-gradient(ellipse_at_center,black,transparent_75%)]">
            <div class="absolute inset-0 bg-[linear-gradient(to_right,var(--border)_1px,transparent_1px),linear-gradient(to_bottom,var(--border)_1px,transparent_1px)] bg-[size:12px_12px]"></div>
            <span class="bg-primary/30 absolute top-6 left-12 block size-3"></span>
            <span class="bg-primary/20 absolute top-12 left-24 block size-3"></span>
        </div>
    }
    .into_any()
}

fn illustration_thumb() -> AnyView {
    view! {
        <div class="relative flex size-24 items-center justify-center">
            <span class="border-foreground/15 absolute inset-0 rounded-full border"></span>
            <span class="border-foreground/10 absolute inset-5 rounded-full border"></span>
            <span class="keycap-3d flex size-7 items-center justify-center rounded-lg">
                <span class="bg-primary block size-2.5 rounded-full"></span>
            </span>
            <span class="absolute top-1 left-9">
                <SeriesDot series=2 />
            </span>
            <span class="absolute right-2 bottom-5">
                <SeriesDot series=4 />
            </span>
            <span class="absolute bottom-7 left-6">
                <SeriesDot series=3 />
            </span>
        </div>
    }
    .into_any()
}

fn text_effect_thumb() -> AnyView {
    view! {
        <div class="flex items-center gap-1">
            <span class="text-foreground text-3xl font-semibold">
                "Type"
            </span>
            <span class="bg-primary block h-7 w-0.5 rounded-full"></span>
        </div>
    }
    .into_any()
}

fn effect_thumb() -> AnyView {
    view! {
        <div class="relative h-20 w-28">
            <span class="bg-card hairline-ring ring-foreground/12 absolute inset-x-4 top-2 bottom-2 block origin-bottom -rotate-12 rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.05)]"></span>
            <span class="bg-card hairline-ring ring-foreground/12 absolute inset-x-4 top-2 bottom-2 block origin-bottom rotate-12 rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.05)]"></span>
            <span class="bg-card hairline-ring ring-foreground/12 absolute inset-x-4 top-1 bottom-3 flex flex-col gap-1.5 rounded-lg p-2 shadow-[0_1px_2px_rgb(0_0_0/0.05)]">
                <StrongLine class="w-10" />
                <Line class="w-12" />
            </span>
        </div>
    }
    .into_any()
}

fn loading_thumb() -> AnyView {
    view! {
        <div class="relative flex w-44 flex-col gap-2 overflow-hidden">
            <div class="flex items-center gap-2">
                <span class="bg-foreground/10 block size-6 rounded-full"></span>
                <div class="flex flex-col gap-1.5">
                    <Line class="w-20" />
                    <Line class="w-12" />
                </div>
            </div>
            <Line class="w-36" />
            <Line class="w-28" />
            <span class="via-card/80 absolute inset-y-0 left-12 block w-10 -skew-x-12 bg-gradient-to-r from-transparent to-transparent"></span>
        </div>
    }
    .into_any()
}

/// The picture of each category, by its slug.
fn thumbnail_of(slug: &str) -> Option<fn() -> AnyView> {
    let thumbnail = match slug {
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
        _ => return None,
    };
    Some(thumbnail)
}

#[component]
pub fn CategoryThumbnail(slug: &'static str) -> impl IntoView {
    let thumbnail = thumbnail_of(slug);
    let thumbnail = thumbnail.map(|draw| draw());
    view! {
        <div
            aria-hidden="true"
            class="bg-foreground/[0.025] flex aspect-[4/3] items-center justify-center overflow-hidden rounded-lg"
        >
            {thumbnail}
        </div>
    }
}
