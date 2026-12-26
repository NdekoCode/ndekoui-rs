use leptos::prelude::*;
use ndekoui_leptos::cn;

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
    #[prop(into)] title: String,
    #[prop(into)] color: String,
    #[prop(into)] count: Signal<usize>,
    #[prop(into, optional)] limit: MaybeProp<usize>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let count_text = move || count_text_of(count.get(), limit.get());
    let count_classes = move || cn(&[COUNT, fullness_of(count.get(), limit.get())]);
    view! {
        <header class="flex h-7 min-w-0 items-center gap-2 ps-1">
            <span
                aria-hidden="true"
                style=format!("background:{color}")
                class="size-2 shrink-0 rounded-full"
            ></span>
            <h4 class="truncate text-[13px] font-medium">{title}</h4>
            <span class=count_classes>{count_text}</span>
            <div class="ms-auto flex shrink-0 items-center">
                {children.map(|children| children())}
            </div>
        </header>
    }
}
