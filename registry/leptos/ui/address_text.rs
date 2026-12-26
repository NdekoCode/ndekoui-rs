use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::copy_button::CopyButton;

const ADDRESS: &str = "inline-flex max-w-full min-w-0 items-center gap-1";

const VALUE: &str = "group/value focus-visible:ring-ring/25 min-w-0 rounded-sm px-1 font-mono text-[13px] break-all outline-none focus-visible:ring-[3px]";

const SHORT: &str = "whitespace-nowrap group-focus/value:hidden";

const FULL: &str = "hidden group-focus/value:inline";

const HEAD: usize = 8;

const TAIL: usize = 6;

pub fn short_address_of(address: &str) -> String {
    let characters: Vec<char> = address.chars().collect();
    let count = characters.len();
    let shortest = HEAD + TAIL + 1;
    if count <= shortest {
        return address.to_string();
    }
    let tail_start = count - TAIL;
    let head: String = characters[..HEAD].iter().collect();
    let tail: String = characters[tail_start..].iter().collect();
    format!("{head}…{tail}")
}

#[component]
pub fn AddressText(
    #[prop(into)] value: Signal<String>,
    #[prop(into, default = "Copy address".into())] copy_label: Signal<String>,
    #[prop(default = true)] is_copyable: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[ADDRESS, &caller_classes])
    };
    let short = move || short_address_of(&value.get());
    let full = move || value.get();
    let copy_button = is_copyable.then(|| view! { <CopyButton text=value label=copy_label /> });
    view! {
        <span data-slot="address-text" class=classes>
            <span tabindex="0" class=VALUE>
                <span class="sr-only">{full}</span>
                <span aria-hidden="true" class=SHORT>
                    {short}
                </span>
                <span aria-hidden="true" class=FULL>
                    {full}
                </span>
            </span>
            {copy_button}
        </span>
    }
}
