use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::SendIcon;

use crate::components::button::{Button, ButtonSize};

use self::parts::picker::{EmojiPicker, use_picker_memory};

const FRAME: &str = "surface-raised w-76 max-w-full overflow-hidden rounded-xl";

const COMPOSER: &str = "bg-card hairline-ring ring-border flex items-center gap-2 rounded-xl py-1.5 pr-1.5 pl-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const FIELD: &str = "placeholder:text-muted-foreground/75 min-w-0 flex-1 bg-transparent text-base outline-none md:text-[13px]";

const SENT: &str = "bg-primary/10 text-foreground ml-auto w-fit max-w-full rounded-xl px-3 py-2 text-[13px] wrap-break-word transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-1 starting:opacity-0";

const FIRST_TEXT: &str = "The oven is fixed ";

fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

#[component]
pub fn EmojiPicker01() -> Element {
    let memory = use_picker_memory();
    let mut text = use_signal(|| FIRST_TEXT.to_string());
    let mut sent = use_signal(|| None::<String>);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let current = text.peek().clone();
        if is_blank(&current) {
            return;
        }
        sent.set(Some(current));
        text.set(String::new());
    };
    rsx! {
        section { aria_label: "Message with emoji", class: "flex w-full max-w-76 flex-col gap-3",
            div { role: "status", class: "min-h-9",
                if let Some(sent) = sent() {
                    p { class: SENT, "{sent}" }
                }
            }
            div { class: cn(&[FRAME, "w-full"]),
                EmojiPicker { memory, on_pick: move |glyph: String| text.write().push_str(&glyph) }
            }
            form { class: COMPOSER, onsubmit: submit,
                input {
                    r#type: "text",
                    aria_label: "Message",
                    placeholder: "Write a message",
                    class: FIELD,
                    value: text(),
                    oninput: move |event: FormEvent| text.set(event.value()),
                }
                Button {
                    r#type: "submit",
                    size: ButtonSize::IconSm,
                    aria_label: "Send the message",
                    disabled: is_blank(&text.read()),
                    SendIcon {}
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
