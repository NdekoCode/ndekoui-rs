use dioxus::prelude::*;
use ndekoui_dioxus::tabs::{
    TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tabs::{Tabs, TabsPanel, TabsTab};

struct Queue {
    value: &'static str,
    label: &'static str,
    count: i32,
}

const QUEUES: [Queue; 3] = [
    Queue {
        value: "to-do",
        label: "To do",
        count: 3,
    },
    Queue {
        value: "in-review",
        label: "In review",
        count: 0,
    },
    Queue {
        value: "done",
        label: "Done",
        count: 7,
    },
];

const INDICATOR: &str = "pointer-events-none absolute top-0 left-0 h-(--active-tab-height) w-(--active-tab-width) translate-x-(--active-tab-left) rounded-lg bg-foreground/[0.05] transition-[translate,width] duration-200 ease-(--ease-out-strong)";

const STACKED_TAB: &str = "group/tab flex-1 flex-col gap-1.5 rounded-lg p-3 text-xs";

const COUNT: &str = concat!(
    "keycap-3d inline-flex h-5 min-w-5 items-center justify-center rounded-[5px] px-1 text-[11px] font-medium tabular-nums text-muted-foreground ",
    "opacity-50 transition-opacity group-data-active/tab:opacity-100",
);

fn summary_of(count: i32) -> String {
    if count == 0 {
        return "No tasks in this list.".to_string();
    }
    if count == 1 {
        return "1 task in this list.".to_string();
    }
    format!("{count} tasks in this list.")
}

/// A count above each label, dimmed until its tab is active.
#[component]
pub fn Tabs14() -> Element {
    rsx! {
        Tabs { default_value: "to-do", class: "w-full",
            TabsListPrimitive { class: "relative mx-auto flex w-full max-w-xs",
                for queue in QUEUES.iter() {
                    TabsTab {
                        key: "{queue.value}",
                        value: "{queue.value}",
                        class: STACKED_TAB,
                        span { class: COUNT, "{queue.count}" }
                        "{queue.label}"
                    }
                }
                TabsIndicatorPrimitive { class: INDICATOR }
            }
            AnimatedSize {
                for queue in QUEUES.iter() {
                    TabsPanel { key: "{queue.value}", value: "{queue.value}",
                        p { class: "text-muted-foreground p-4 text-center text-xs",
                            {summary_of(queue.count)}
                        }
                    }
                }
            }
        }
    }
}
