use dioxus::prelude::*;

use super::offscreen_pause::next_region_id;
use super::page_events::use_page_events;

const NEAR_WATCH: &str = r#"
const nearMargin = "240px 0px";
const regionId = await dioxus.recv();
const region = document.getElementById(regionId);
if (region !== null) {
  const observer = new IntersectionObserver(
    (entries) => {
      const latest = entries.at(-1);
      if (latest.isIntersecting) {
        observer.disconnect();
        dioxus.send(true);
      }
    },
    { rootMargin: nearMargin },
  );
  observer.observe(region);
  await dioxus.recv();
  observer.disconnect();
}
"#;

pub struct NearScreen {
    pub region_id: String,
    pub is_near: Signal<bool>,
}

pub fn use_near_screen() -> NearScreen {
    let region_id = use_hook(next_region_id);
    let mut is_near = use_signal(|| false);
    let follow = move |has_come: bool| is_near.set(has_come);
    let watch = use_page_events(NEAR_WATCH, follow);
    let watched_id = region_id.clone();
    use_effect(move || {
        let _ = watch.send(watched_id.clone());
    });
    NearScreen { region_id, is_near }
}
