use leptos::prelude::*;
use ndekoui_leptos::tabs::{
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

fn queue_of(queue: &Queue) -> impl IntoView + use<> {
    let value = queue.value;
    let text = queue.count;
    let text_2 = queue.label;
    view! {
        <TabsTab value=value class=STACKED_TAB>
            <span class=COUNT>{text}</span>
            {text_2}
        </TabsTab>
    }
}

fn queue_of_2(queue: &Queue) -> impl IntoView + use<> {
    let value = queue.value;
    let text = summary_of(queue.count);
    view! {
        <TabsPanel value=value>
            <p class="text-muted-foreground p-4 text-center text-xs">{text.clone()}</p>
        </TabsPanel>
    }
}

/// A count above each label, dimmed until its tab is active.
#[component]
pub fn Tabs14() -> impl IntoView {
    let queues = move || {
        let queues = QUEUES.iter().map(queue_of);
        queues.collect_view()
    };
    let queues_2 = move || {
        let queues_2 = QUEUES.iter().map(queue_of_2);
        queues_2.collect_view()
    };
    view! {
        <Tabs default_value="to-do" class="w-full">
            <TabsListPrimitive class="relative mx-auto flex w-full max-w-xs">
                {queues}
                <TabsIndicatorPrimitive class=INDICATOR />
            </TabsListPrimitive>
            <AnimatedSize>{queues_2}</AnimatedSize>
        </Tabs>
    }
}
