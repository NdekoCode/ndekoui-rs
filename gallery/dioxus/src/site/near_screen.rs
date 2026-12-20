//! Tells once a region comes near the window, as the `useInView` of
//! `app/_site/scaled-frame.tsx` does, so what it holds is drawn a little
//! before it shows, then kept.

use dioxus::prelude::*;

use super::offscreen_pause::next_region_id;
use super::page_events::use_page_events;

/// Watches the region whose id it receives, and sends `true` once it comes
/// within 240px of the window. It stops watching then, or once it receives
/// `null`.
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

/// A region watched until it comes near the window.
pub struct NearScreen {
    /// The id the region takes, by which the page script finds it.
    pub region_id: String,
    /// Whether the region has come near since it was drawn.
    pub is_near: Signal<bool>,
}

/// Watches the region that takes the returned id.
pub fn use_near_screen() -> NearScreen {
    let region_id = use_hook(next_region_id);
    let mut is_near = use_signal(|| false);
    let follow = move |has_come: bool| is_near.set(has_come);
    let watch = use_page_events(NEAR_WATCH, follow);
    // Effects run once the region is on the page, where the script finds it.
    let watched_id = region_id.clone();
    use_effect(move || {
        let _ = watch.send(watched_id.clone());
    });
    NearScreen { region_id, is_near }
}
