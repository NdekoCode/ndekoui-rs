use leptos::prelude::*;

use crate::components::core::marquee::Marquee;
use crate::mcp::client_mark::client_mark_of;
use crate::mcp::content::{CLIENTS, Client, OTHER_CLIENT_ID};
use crate::site::tray::{Tray, TrayCell};

const LOGO_GAP_PX: f64 = 44.0;

const LAP_SECONDS: f64 = 46.0;

fn tool_view_of(client: &'static Client) -> impl IntoView {
    view! {
        <span class="text-foreground/65 flex shrink-0 items-center gap-2.5 text-[15px] font-medium whitespace-nowrap">
            <span class="flex grayscale [&_svg]:size-6">{client_mark_of(client.mark)}</span>
            {client.name}
        </span>
    }
}

fn tool_views() -> impl IntoView {
    let tools = CLIENTS.iter().filter(|client| client.id != OTHER_CLIENT_ID);
    tools.map(tool_view_of).collect_view()
}

#[component]
pub fn ToolsStrip() -> impl IntoView {
    view! {
        <Tray class="md:grid-cols-[17rem_minmax(0,1fr)]">
            <TrayCell class="text-muted-foreground flex items-center px-5 py-4 text-sm md:py-6">
                "Works in the tools you already use"
            </TrayCell>
            <TrayCell class="flex items-center overflow-hidden py-4 md:py-6">
                <Marquee gap=LOGO_GAP_PX duration=LAP_SECONDS>
                    {tool_views()}
                </Marquee>
            </TrayCell>
        </Tray>
    }
}
