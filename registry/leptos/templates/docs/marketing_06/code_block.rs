use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::copy_button::CopyButton;

pub const CODE_TRAY: &str = "bg-foreground/[0.04] rounded-lg";

const CODE: &str = "focus-visible:ring-ring/25 relative overflow-x-auto py-2.5 ps-3 pe-10 font-mono text-[12.5px] leading-relaxed outline-none focus-visible:ring-[3px]";

/// A block of code in a tray the keyboard can scroll, with its own copy button.
#[component]
pub fn CodeBlock(code: &'static str) -> impl IntoView {
    let class = cn(&[CODE_TRAY, CODE]);
    view! {
        <div class="relative">
            <pre tabindex="0" class=class>
                <code>{code}</code>
            </pre>
            <CopyButton text=code label="Copy the code" class="absolute end-1.5 top-1.5" />
        </div>
    }
}
