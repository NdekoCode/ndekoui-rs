use std::cell::RefCell;
use std::rc::Rc;

use leptos::html::Canvas;
use leptos::prelude::*;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::{use_document_visible, use_in_view};

use super::canvas_stage::{SharedScene, Stage, mount_stage};
use super::point_field::{StopSpec, create_point_scene};

/// The canvas shows as soon as any part of its box touches the screen.
const ON_SCREEN_SHARE: f64 = 0.0;

fn show_stage(stage: &Option<Stage>, is_showing: bool) {
    if let Some(stage) = stage {
        stage.follow_showing(is_showing);
    }
}

/// The field of points behind the whole page: it gathers into one shape per
/// part of the page and flows into the next as the page scrolls. It is
/// decoration, so it lets every pointer event through and hides from
/// assistive technology.
#[component]
pub fn PointBackdrop(stops: &'static [StopSpec]) -> impl IntoView {
    let canvas = NodeRef::<Canvas>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_on_screen = use_in_view(canvas, ON_SCREEN_SHARE);
    let is_tab_shown = use_document_visible();
    let is_showing = Signal::derive(move || {
        let on_screen = is_on_screen.get();
        on_screen && is_tab_shown.get()
    });
    let stage = StoredValue::new_local(None::<Stage>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_still = should_reduce_motion.get();
        let Some(element) = canvas.get() else {
            return;
        };
        let previous = stage.try_update_value(Option::take);
        drop(previous);
        let field = create_point_scene(stops);
        let scene: SharedScene = Rc::new(RefCell::new(field));
        let mounted = mount_stage(element, scene, is_still);
        let showing = is_showing.get_untracked();
        show_stage(&mounted, showing);
        stage.set_value(mounted);
    });
    Effect::new(move |_| {
        let showing = is_showing.get();
        let _ = stage.try_with_value(|mounted| show_stage(mounted, showing));
    });
    on_cleanup(move || {
        let ended = stage.try_update_value(Option::take);
        drop(ended);
    });

    view! {
        <canvas
            node_ref=canvas
            aria-hidden="true"
            style="color:var(--primary)"
            class="decoration-foreground pointer-events-none fixed inset-0 z-0 size-full"
        ></canvas>
    }
}
