//! The settle's demo, as `app/kit/_demos/ai-live.tsx` draws it in ndekoui.

use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::settle::{Settle, SettleItem};

/// Three lines that settle in, and a button that plays them again.
#[component]
pub fn SettleDemo() -> impl IntoView {
    let round = RwSignal::new(0_u32);
    let replay = move |_| round.update(|current| *current += 1);
    // A new round mounts new elements, as `key={round}` does: a closure
    // alone would patch the elements already on the page.
    let rounds = move || [round.get()];

    view! {
        <div class="flex flex-col items-start gap-3 text-[13px]">
            <For each=rounds key=|current| *current let:_current>
                <Settle is_shown=true class="flex flex-col gap-1.5">
                    <SettleItem class="font-medium">"Quarterly vendor review"</SettleItem>
                    <SettleItem class="text-muted-foreground">"Six lines above the list price"</SettleItem>
                    <SettleItem class="text-muted-foreground">"A credit request waits for you"</SettleItem>
                </Settle>
            </For>
            <Button r#type="button" variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=replay>
                "Play again"
            </Button>
        </div>
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <SettleDemo /> }.into_any()
}
