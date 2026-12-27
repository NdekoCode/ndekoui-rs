use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const COUNT: &str = "text-muted-foreground bg-foreground/[0.06] inline-flex h-5 min-w-5 items-center justify-center rounded-sm px-1.5 text-xs tabular-nums transition-colors duration-150";

const COUNT_FULL: &str = "bg-warning/10 text-warning-foreground";

fn count_text_of(count: usize, limit: Option<usize>) -> String {
    let Some(limit) = limit else {
        return count.to_string();
    };
    format!("{count} of {limit}")
}

fn fullness_of(count: usize, limit: Option<usize>) -> &'static str {
    let is_full = limit.is_some_and(|limit| count >= limit);
    if is_full {
        return COUNT_FULL;
    }
    ""
}

#[component]
pub fn LaneHead(
    #[props(into)] title: String,
    #[props(into)] color: String,
    count: usize,
    limit: Option<usize>,
    children: Element,
) -> Element {
    rsx! {
        header { class: "flex h-7 min-w-0 items-center gap-2 ps-1",
            span {
                "aria-hidden": "true",
                style: "background:{color}",
                class: "size-2 shrink-0 rounded-full",
            }
            h4 { class: "truncate text-[13px] font-medium", "{title}" }
            span { class: cn(&[COUNT, fullness_of(count, limit)]), "{count_text_of(count, limit)}" }
            div { class: "ms-auto flex shrink-0 items-center", {children} }
        }
    }
}
