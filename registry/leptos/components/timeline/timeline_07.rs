use leptos::prelude::*;

use super::parts::ago_time::AgoTime;
use super::parts::markers::{MARKER, MARKER_RAIL, MARKER_ROW};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineHeader, TimelineIndicator, TimelineItem, TimelineSeparator,
    TimelineTitle,
};

struct Remark {
    author: &'static str,
    action: &'static str,
    text: &'static str,
    at: &'static str,
}

const REVIEW_THREAD: [Remark; 4] = [
    Remark {
        author: "Noor Rahimi",
        action: "shared round two",
        text: "Three label options for the cocoa tin. Option B keeps the oat stalk from the old pack.",
        at: "2026-11-12T11:55:00",
    },
    Remark {
        author: "Tobias Lindqvist",
        action: "left a note",
        text: "B reads best from the shelf. The weight line gets hard to read under 40 mm though.",
        at: "2026-11-12T13:10:00",
    },
    Remark {
        author: "Wanjiru Kamau",
        action: "asked you to check it",
        text: "Can you look at the clear zone around the barcode before Thursday?",
        at: "2026-11-12T14:15:00",
    },
    Remark {
        author: "Idris Okoye",
        action: "approved option B",
        text: "Approved with the larger weight line. It goes to the printer tonight.",
        at: "2026-11-12T14:50:00",
    },
];

const ROW_SPACING: &str = "group-data-[orientation=vertical]/timeline:not-last:pb-8";

const BUBBLE: &str = "bg-foreground/[0.04] text-foreground mt-2 rounded-xl px-3 py-2.5";

fn row_classes() -> String {
    format!("{MARKER_ROW} {ROW_SPACING}")
}

fn portrait_frame_classes() -> String {
    format!("{MARKER} border-none bg-transparent")
}

fn remark_of(remark: &'static Remark, step: u32) -> impl IntoView + use<> {
    let author = remark.author;
    let action = remark.action;
    let text = remark.text;
    let at = remark.at;
    view! {
        <TimelineItem step=step attr:role="listitem" class=row_classes()>
            <TimelineHeader>
                <TimelineIndicator class=portrait_frame_classes()>
                    <Avatar seed=author class="size-(--marker)" />
                </TimelineIndicator>
                <TimelineSeparator class=MARKER_RAIL />
                <TimelineTitle class="mt-0.5">
                    {author}
                    " "
                    <span class="text-muted-foreground font-normal">{action}</span>
                </TimelineTitle>
            </TimelineHeader>
            <TimelineContent class=BUBBLE>
                {text} <AgoTime at=at class="mt-1" />
            </TimelineContent>
        </TimelineItem>
    }
}

/// A review thread on a timeline, each remark under its author's portrait.
#[component]
pub fn Timeline07() -> impl IntoView {
    let remarks = move || {
        let remarks = REVIEW_THREAD.iter().zip(1u32..);
        let remarks = remarks.map(|(remark, step)| remark_of(remark, step));
        remarks.collect_view()
    };
    view! {
        <Timeline
            attr:role="list"
            attr:aria-label="Review of the Oatfield label"
            class="w-full max-w-md [--marker:1.5rem]"
        >
            {remarks}
        </Timeline>
    }
}
