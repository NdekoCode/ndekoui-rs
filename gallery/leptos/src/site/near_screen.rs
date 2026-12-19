//! Tells once a region comes near the window, as the `useInView` of
//! `app/_site/scaled-frame.tsx` does, so what it holds is drawn a little
//! before it shows, then kept.

use leptos::html::Div;
use leptos::prelude::*;

use super::offscreen_pause::ViewWatch;

const NEAR_MARGIN: &str = "240px 0px";

/// Whether `region` has come within 240px of the window since it was drawn.
pub fn use_near_screen(region: NodeRef<Div>) -> RwSignal<bool> {
    let is_near = RwSignal::new(false);

    Effect::new(move |_| {
        // Read first, so the effect runs again once the region is near, which
        // drops the watch below.
        let has_come = is_near.get();
        if has_come {
            return;
        }
        let Some(element) = region.get() else {
            return;
        };
        let report = move |is_on_screen: bool| {
            if is_on_screen {
                is_near.set(true);
            }
        };
        let Some(watch) = ViewWatch::new(&element, NEAR_MARGIN, report) else {
            is_near.set(true);
            return;
        };
        let _ = StoredValue::new_local(watch);
    });

    is_near
}
