use leptos::prelude::*;

use crate::components::core::scroll_text_marquee::ScrollTextMarquee;

#[component]
pub fn ScrollTextMarqueeBidirectional() -> impl IntoView {
    view! {
        <div class="flex w-full flex-col py-12">
            <ScrollTextMarquee bidirectional=true speed=40.0 class="text-foreground">
                "Boards that follow the way your team works"
                <span aria-hidden="true" class="text-muted-foreground/40 pl-[0.4em]">
                    "/"
                </span>
            </ScrollTextMarquee>
        </div>
    }
}
