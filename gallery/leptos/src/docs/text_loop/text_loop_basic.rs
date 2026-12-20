//! `app/docs/text-loop/text-loop-basic.tsx` of ndekoui.

use crate::components::core::text_loop::TextLoop;
use leptos::prelude::*;

#[component]
pub fn TextLoopBasic() -> impl IntoView {
    let items = vec![
        ViewFn::from(|| view! { <span>"Search projects"</span> }),
        ViewFn::from(|| view! { <span>"Find a teammate"</span> }),
        ViewFn::from(|| view! { <span>"Open a recent file"</span> }),
        ViewFn::from(|| view! { <span>"Jump to settings"</span> }),
    ];

    view! { <TextLoop items=items class="text-muted-foreground text-[13px]" /> }
}
