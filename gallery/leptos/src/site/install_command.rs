use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::copy_button::CopyButton;

const ADD_COMMAND: &str = "cargo ndekoui add";

pub fn install_command_of(item_name: &str) -> String {
    format!("{ADD_COMMAND} {item_name}")
}

#[component]
pub fn InstallCommand(
    item_name: &'static str,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let command = install_command_of(item_name);
    let container_class = cn(&[
        "bg-foreground/[0.04] flex min-w-0 items-center rounded-lg p-0.5",
        class,
    ]);
    view! {
        <div class=container_class>
            <code class="text-muted-foreground flex min-w-0 items-center ps-2 pe-1 font-mono text-xs whitespace-nowrap">
                <span class="me-[1ch] min-w-0 truncate">{ADD_COMMAND}</span>
                <span class="text-foreground shrink-0">{item_name}</span>
            </code>
            <CopyButton value=command label="Copy install command" />
        </div>
    }
}
