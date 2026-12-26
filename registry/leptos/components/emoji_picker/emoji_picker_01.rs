use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::SendIcon;

use crate::components::ui::button::{Button, ButtonSize};

use super::parts::picker::{EmojiPicker, use_picker_memory};

const FRAME: &str = "surface-raised w-76 max-w-full overflow-hidden rounded-xl";

const COMPOSER: &str = "bg-card hairline-ring ring-border flex items-center gap-2 rounded-xl py-1.5 pr-1.5 pl-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const FIELD: &str = "placeholder:text-muted-foreground/75 min-w-0 flex-1 bg-transparent text-base outline-none md:text-[13px]";

const SENT: &str = "bg-primary/10 text-foreground ml-auto w-fit max-w-full rounded-xl px-3 py-2 text-[13px] wrap-break-word transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-1 starting:opacity-0";

const FIRST_TEXT: &str = "The oven is fixed ";

fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

#[component]
pub fn EmojiPicker01() -> impl IntoView {
    let memory = use_picker_memory();
    let text = RwSignal::new(FIRST_TEXT.to_string());
    let sent = RwSignal::new(None::<String>);
    let cannot_send = Signal::derive(move || text.with(|text| is_blank(text)));
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let current = text.get_untracked();
        if is_blank(&current) {
            return;
        }
        sent.set(Some(current));
        text.set(String::new());
    };
    let add = move |glyph: String| text.update(|text| text.push_str(&glyph));
    view! {
        <section aria-label="Message with emoji" class="flex w-full max-w-76 flex-col gap-3">
            <div role="status" class="min-h-9">
                {move || sent.get().map(|sent| view! { <p class=SENT>{sent}</p> })}
            </div>
            <div class=cn(&[FRAME, "w-full"])>
                <EmojiPicker memory=memory on_pick=add />
            </div>
            <form class=COMPOSER on:submit=submit>
                <input
                    type="text"
                    aria-label="Message"
                    placeholder="Write a message"
                    class=FIELD
                    prop:value=move || text.get()
                    on:input=move |event| text.set(event_target_value(&event))
                />
                <Button
                    r#type="submit"
                    size=ButtonSize::IconSm
                    attr:aria-label="Send the message"
                    disabled=cannot_send
                >
                    <SendIcon />
                </Button>
            </form>
        </section>
    }
}
