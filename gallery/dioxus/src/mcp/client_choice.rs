//! The client whose steps the page shows, as
//! `app/mcp/_components/client-choice.tsx` picks it.

use dioxus::prelude::*;
use ndekoui_dioxus::time::wait_ms;

use super::content::{SETUP_SECTION_ID, client_tab_id_of, requested_client_id};
use crate::site::query_of;

/// Leaves the browser time to place the page on arrival, which would undo
/// the scroll to the steps.
const ARRIVAL_DELAY_MS: u64 = 300;

/// Brings the section whose id it receives into view, then gives the focus
/// to the tab whose id it receives.
const SHOW_STEPS: &str = r#"
const [sectionId, tabId] = await dioxus.recv();
const query = window.matchMedia("(prefers-reduced-motion: reduce)");
let behavior = "smooth";
if (query.matches) {
  behavior = "auto";
}
const section = document.getElementById(sectionId);
section?.scrollIntoView({ behavior, block: "start" });
const tab = document.getElementById(tabId);
tab?.focus({ preventScroll: true });
"#;

async fn show_steps(client_id: &'static str) {
    let tab_id = client_tab_id_of(client_id);
    let show = document::eval(SHOW_STEPS);
    let _ = show.send((SETUP_SECTION_ID, tab_id));
    let _ = show.await;
}

/// Selects a client and brings its steps into view.
pub fn show_client(chosen: Signal<&'static str>, client_id: &'static str) {
    let mut chosen = chosen;
    chosen.set(client_id);
    spawn(show_steps(client_id));
}

/// Shows the client the address names, as in `?client=cursor`, once the page
/// has arrived.
pub fn use_requested_client(chosen: Signal<&'static str>) {
    use_future(move || async move {
        let route = history().current_route();
        let query = query_of(&route);
        let Some(client_id) = requested_client_id(query) else {
            return;
        };
        wait_ms(ARRIVAL_DELAY_MS).await;
        show_client(chosen, client_id);
    });
}
