use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ArrowRightIcon, ArrowUpIcon, BadgeCheckIcon, MessageIcon, OfficeBuildingIcon,
};

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::components::ui::avatar::Avatar;

use super::mega_inks::{NIGHT, SHEET};

#[derive(Clone, Copy, PartialEq, Eq)]
enum PillTone {
    Neutral,
    Open,
    Progress,
    Done,
}

impl PillTone {
    fn class(self) -> &'static str {
        match self {
            Self::Neutral => "bg-foreground/5 text-muted-foreground dark:bg-foreground/12",
            Self::Open => {
                "bg-[oklch(0.45_0.115_78)]/14 text-[oklch(0.45_0.115_78)] dark:bg-[oklch(0.86_0.13_86)]/14 dark:text-[oklch(0.86_0.13_86)]"
            }
            Self::Progress => {
                "bg-[oklch(0.5_0.12_75)]/15 text-[oklch(0.5_0.12_75)] dark:bg-[oklch(0.8_0.13_80)]/15 dark:text-[oklch(0.8_0.13_80)]"
            }
            Self::Done => {
                "bg-[oklch(0.47_0.13_155)]/12 text-[oklch(0.47_0.13_155)] dark:bg-[oklch(0.7_0.14_155)]/12 dark:text-[oklch(0.7_0.14_155)]"
            }
        }
    }
}

const PILL: &str =
    "inline-flex h-5 shrink-0 items-center rounded-full px-2 text-[11px] font-medium";

const SHEET_TOP: &str = "rounded-t-xl";

const VOTERS: [&str; 4] = ["Lena Fischer", "Marco Silva", "Aiko Tanaka", "Sam Okoro"];

struct PlanItem {
    name: &'static str,
    status: &'static str,
    tone: PillTone,
}

const PLAN: [PlanItem; 3] = [
    PlanItem {
        name: "Night theme",
        status: "Shipped",
        tone: PillTone::Done,
    },
    PlanItem {
        name: "Guest access",
        status: "In progress",
        tone: PillTone::Progress,
    },
    PlanItem {
        name: "Print view",
        status: "Planned",
        tone: PillTone::Neutral,
    },
];

const BUBBLE: &str =
    "absolute flex aspect-square items-center justify-center rounded-full font-semibold";

struct Bubble {
    label: &'static str,
    class: &'static str,
}

const BUBBLES: [Bubble; 3] = [
    Bubble {
        label: "Speed",
        class: "top-10 -left-7 w-40 bg-[oklch(0.55_0.2_20)] text-lg text-white",
    },
    Bubble {
        label: "Invoices",
        class: "top-0 right-0 w-22 bg-white/85 text-sm text-[oklch(0.28_0.08_10)]",
    },
    Bubble {
        label: "Search",
        class: "top-28 -right-2 w-18 bg-white/60 text-[13px] text-[oklch(0.28_0.08_10)] dark:bg-white/75",
    },
];

const TOOLS: [BrandSlug; 6] = [
    BrandSlug::Figma,
    BrandSlug::GitHub,
    BrandSlug::Discord,
    BrandSlug::Linear,
    BrandSlug::Jira,
    BrandSlug::Notion,
];

const CHIP: &str = "mb-4 flex items-center gap-2 rounded-lg px-3 py-2 text-[13px]/5 font-medium";

const PICTURE_HEIGHT: &str = "h-38";

struct CodeField {
    name: &'static str,
    value: &'static str,
    end: &'static str,
}

const CODE_FIELDS: [CodeField; 3] = [
    CodeField {
        name: "\"name\": ",
        value: "\"Atlas\"",
        end: ",",
    },
    CodeField {
        name: "\"owner\": ",
        value: "\"Lena\"",
        end: ",",
    },
    CodeField {
        name: "\"state\": ",
        value: "\"active\"",
        end: "",
    },
];

#[component]
fn Pill(tone: PillTone, children: Children) -> impl IntoView {
    let pill_class = cn(&[PILL, tone.class()]);
    view! { <span class=pill_class>{children()}</span> }
}

pub fn request_picture() -> AnyView {
    let sheet_class = cn(&[SHEET, SHEET_TOP, "p-3 pb-4"]);
    let voters = VOTERS.into_iter().map(|voter| {
        view! { <Avatar seed=voter class="ring-card size-6 ring-2" /> }
    });
    let voters = voters.collect_view();
    view! {
        <div class=sheet_class>
            <div class="flex gap-2.5">
                <span class="bg-primary/10 hairline-ring ring-primary/25 flex size-9 shrink-0 items-center justify-center rounded-md">
                    <ArrowUpIcon stroke_width=1.5 class="text-primary size-5" />
                </span>
                <div class="min-w-0">
                    <p class="text-[13px]/4 font-medium">"Export to a table"</p>
                    <span class="mt-2 flex -space-x-1.5">{voters}</span>
                </div>
            </div>
            <p class="bg-primary/10 text-primary-ink mt-3 rounded-md p-2 text-xs font-medium">
                "Added this morning"
            </p>
        </div>
    }
    .into_any()
}

pub fn plan_picture() -> AnyView {
    let sheet_class = cn(&[SHEET, SHEET_TOP, "px-3 py-1.5"]);
    let rows = PLAN.into_iter().map(|item| {
        view! {
            <li class="flex items-center justify-between gap-2 py-1.5 text-[13px]/5 font-medium">
                {item.name}
                <Pill tone=item.tone>{item.status}</Pill>
            </li>
        }
    });
    let rows = rows.collect_view();
    view! { <ul class=sheet_class>{rows}</ul> }.into_any()
}

pub fn bubble_picture() -> AnyView {
    let bubbles = BUBBLES.into_iter().map(|bubble| {
        let bubble_class = cn(&[BUBBLE, bubble.class]);
        view! { <span class=bubble_class>{bubble.label}</span> }
    });
    let bubbles = bubbles.collect_view();
    view! { <div class="relative h-52">{bubbles}</div> }.into_any()
}

pub fn tools_picture() -> AnyView {
    let tools = TOOLS.into_iter().map(|tool| {
        view! {
            <span class="flex h-16 items-center justify-center rounded-lg bg-white">
                <BrandLogo brand=tool class="size-7 dark:text-(--brand)" />
            </span>
        }
    });
    let tools = tools.collect_view();
    view! { <div class="-mb-5 grid grid-cols-3 gap-2">{tools}</div> }.into_any()
}

pub fn team_chip() -> AnyView {
    let chip_class = cn(&[SHEET, CHIP]);
    view! {
        <div class=chip_class>
            <OfficeBuildingIcon stroke_width=1.5 class="text-muted-foreground size-4" />
            "A travel agency"
            <BadgeCheckIcon stroke_width=1.5 class="text-primary-ink ml-auto size-4" />
        </div>
    }
    .into_any()
}

pub fn topic_chip() -> AnyView {
    let chip_class = cn(&[SHEET, CHIP]);
    view! {
        <div class=chip_class>
            <ArrowUpIcon stroke_width=1.5 class="text-primary size-4" />
            "Keyboard shortcuts"
        </div>
    }
    .into_any()
}

pub fn status_chip() -> AnyView {
    let chip_class = cn(&[SHEET, CHIP]);
    view! {
        <div class=chip_class>
            <Pill tone=PillTone::Open>"Draft"</Pill>
            <ArrowRightIcon stroke_width=1.5 class="text-muted-foreground size-3.5" />
            <Pill tone=PillTone::Done>"Published"</Pill>
        </div>
    }
    .into_any()
}

pub fn widget_picture() -> AnyView {
    let sheet_class = cn(&[SHEET, SHEET_TOP, PICTURE_HEIGHT, "p-3"]);
    view! {
        <div class=sheet_class>
            <div class="flex gap-1">
                <span class="bg-foreground/15 size-2 rounded-full"></span>
                <span class="bg-foreground/15 size-2 rounded-full"></span>
                <span class="bg-foreground/15 size-2 rounded-full"></span>
            </div>
            <div class="mt-5 flex items-end justify-end gap-2">
                <p class="bg-foreground/6 rounded-lg px-3 py-2 text-[13px]/5 font-medium">
                    "Need a hand?"
                </p>
                <span class="bg-primary text-primary-foreground flex size-10 shrink-0 items-center justify-center rounded-xl">
                    <MessageIcon stroke_width=1.5 class="size-5" />
                </span>
            </div>
        </div>
    }
    .into_any()
}

pub fn code_picture() -> AnyView {
    let code_class = cn(&[
        NIGHT,
        PICTURE_HEIGHT,
        "rounded-t-xl p-3 font-mono text-xs/5",
    ]);
    let fields = CODE_FIELDS.into_iter().map(|field| {
        view! {
            <p class="pl-3 text-(--ink-muted)">
                {field.name}
                <span class="text-[oklch(0.84_0.14_78)]">{field.value}</span>
                {field.end}
            </p>
        }
    });
    let fields = fields.collect_view();
    view! {
        <div class=code_class>
            <p>
                <span class="text-[oklch(0.8_0.15_150)]">"GET"</span>
                " /v1/projects"
            </p>
            <p class="mt-2 text-(--ink-muted)">"{"</p>
            {fields}
        </div>
    }
    .into_any()
}

pub fn assistant_picture() -> AnyView {
    let picture_class = cn(&[PICTURE_HEIGHT, "text-[13px]/5"]);
    let answer_class = cn(&[SHEET, "mt-2.5 flex gap-2.5 rounded-xl p-3 font-medium"]);
    view! {
        <div class=picture_class>
            <p class="bg-foreground/8 ml-auto w-fit rounded-xl px-3 py-2">"What is due this week?"</p>
            <p class=answer_class>
                <BrandLogo brand=BrandSlug::Claude class="mt-0.5 size-4" />
                "Two tasks. The first one is due on Tuesday."
            </p>
        </div>
    }
    .into_any()
}
