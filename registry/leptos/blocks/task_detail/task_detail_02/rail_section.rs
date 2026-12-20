use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::animated_size::AnimatedSize;

fn chevron_class_of(is_open: bool) -> String {
    let is_closed = !is_open;
    let closed_class = is_closed.then_some("-rotate-90");
    let closed_classes = closed_class.unwrap_or_default();
    cn(&[
        "size-3.5 transition-transform duration-200 ease-(--ease-out-strong)",
        closed_classes,
    ])
}

/// A section of the side rail, folded or unfolded from its title.
#[component]
pub fn RailSection(title: &'static str, children: ChildrenFn) -> impl IntoView {
    let is_open = RwSignal::new(true);
    let content_id = use_id();
    let expanded = move || is_open.get().to_string();
    let chevron_class = Signal::derive(move || chevron_class_of(is_open.get()));
    let toggle = move |_| is_open.update(|open| *open = !*open);
    let controlled = content_id.clone();
    view! {
        <section class="hairline-b border-border py-3 @5xl:px-5">
            <button
                type="button"
                aria-expanded=expanded
                aria-controls=controlled
                on:click=toggle
                class="text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 flex h-7 w-full cursor-pointer items-center justify-between rounded-md text-xs font-medium outline-none focus-visible:ring-[3px]"
            >
                {title}
                <ChevronDownIcon class=chevron_class />
            </button>
            <AnimatedSize>
                <div id=content_id>
                    <Show when=move || is_open.get()>
                        <div class="pt-1 pb-1">{children()}</div>
                    </Show>
                </div>
            </AnimatedSize>
        </section>
    }
}
