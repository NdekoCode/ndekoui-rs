use leptos::html::Canvas;
use leptos::prelude::*;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::showing::use_showing;
use super::stage::{SharedScene, Stage, StageOptions, mount_stage};

const CANVAS_CLASS: &str = "decoration-foreground pointer-events-none absolute inset-0 size-full";

type StoredStage = StoredValue<Option<Stage>, LocalStorage>;

/// What reaches the stage of a canvas from outside it, as React's
/// imperative handle.
#[derive(Clone, Copy)]
pub struct StageHandle {
    stage: StoredStage,
}

impl StageHandle {
    /// Something outside the loop changed the scene: it is drawn again, and
    /// its loop is woken.
    pub fn refresh(&self) {
        let _ = self.stage.try_with_value(refresh_stage);
    }
}

/// A handle for a stage canvas, kept for the life of the component.
pub fn use_stage_handle() -> StageHandle {
    let stage = StoredValue::new_local(None);
    StageHandle { stage }
}

fn refresh_stage(stage: &Option<Stage>) {
    if let Some(stage) = stage {
        stage.refresh();
    }
}

fn reink_stage(stage: &Option<Stage>) {
    if let Some(stage) = stage {
        stage.reink();
    }
}

fn show_stage(stage: &Option<Stage>, is_showing: bool) {
    if let Some(stage) = stage {
        stage.follow_showing(is_showing);
    }
}

/// The one canvas of a background. It fills its parent, lets every pointer
/// event through and is hidden from assistive technology, since it is
/// decoration. A canvas cannot take a colour from a class: the hue rides on
/// its `color` and the neutral of lines on `decoration-foreground`, and the
/// stage reads both from the computed style. No transition may sit on
/// those two, or the stage would read a colour halfway through it.
#[component]
pub fn StageCanvas(
    scene: SharedScene,
    #[prop(into)] hue: Signal<String>,
    #[prop(optional)] is_interactive: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] handle: Option<StageHandle>,
) -> impl IntoView {
    let canvas = NodeRef::<Canvas>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_showing = use_showing(canvas);
    let own_handle = use_stage_handle();
    let handle = handle.unwrap_or(own_handle);
    let stage = handle.stage;
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_still = should_reduce_motion.get();
        let Some(element) = canvas.get() else {
            return;
        };
        let previous = stage.try_update_value(Option::take);
        drop(previous);
        let options = StageOptions {
            is_still,
            is_interactive,
        };
        let mounted = mount_stage(element, scene.clone(), options);
        let showing = is_showing.get_untracked();
        show_stage(&mounted, showing);
        stage.set_value(mounted);
    });
    Effect::new(move |_| {
        hue.track();
        let _ = stage.try_with_value(reink_stage);
    });
    Effect::new(move |_| {
        let showing = is_showing.get();
        let _ = stage.try_with_value(|mounted| show_stage(mounted, showing));
    });
    on_cleanup(move || {
        let ended = stage.try_update_value(Option::take);
        drop(ended);
    });
    let canvas_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[CANVAS_CLASS, &caller_class])
    };
    let canvas_style = move || format!("color:{}", hue.get());
    view! {
        <canvas
            node_ref=canvas
            aria-hidden="true"
            style=canvas_style
            class=canvas_class
        ></canvas>
    }
}
