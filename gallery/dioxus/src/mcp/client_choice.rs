use dioxus::prelude::*;
use ndekoui_dioxus::time::wait_ms;

use super::content::{SETUP_SECTION_ID, client_tab_id_of, requested_client_id};
use crate::site::query_of;

const ARRIVAL_DELAY_MS: u64 = 300;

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

pub fn show_client(chosen: Signal<&'static str>, client_id: &'static str) {
    let mut chosen = chosen;
    chosen.set(client_id);
    spawn(show_steps(client_id));
}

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
