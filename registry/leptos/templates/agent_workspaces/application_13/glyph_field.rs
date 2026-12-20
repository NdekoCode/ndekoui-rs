use leptos::html::Canvas;
use leptos::prelude::*;
use ndekoui_leptos::use_prefers_reduced_motion;

use super::glyph_engine::{GlyphFieldEngine, create_glyph_field};
use super::session::Point;

type StoredEngine = StoredValue<Option<GlyphFieldEngine>, LocalStorage>;

fn set_live_of(engine: &Option<GlyphFieldEngine>, is_live: bool) {
    let Some(engine) = engine else {
        return;
    };
    engine.set_live(is_live);
}

fn aim_demo_of(engine: &Option<GlyphFieldEngine>, point: Option<Point>) {
    let Some(engine) = engine else {
        return;
    };
    engine.aim_demo(point);
}

fn ripple_demo_of(engine: &Option<GlyphFieldEngine>) {
    let Some(engine) = engine else {
        return;
    };
    engine.ripple_demo();
}

/// The field of glyphs behind the content of the element that holds it. It
/// takes its colour and its mono face from the classes of the canvas,
/// draws only while it is in view, and holds one still frame under reduced
/// motion. It is decoration: nothing in it is read aloud.
#[component]
pub fn GlyphField(
    #[prop(into)] is_active: Signal<bool>,
    #[prop(into)] demo_lens: Signal<Option<Point>>,
    #[prop(into)] demo_ripples: Signal<u32>,
) -> impl IntoView {
    let canvas = NodeRef::<Canvas>::new();
    let engine: StoredEngine = StoredValue::new_local(None);
    let seen_ripples = StoredValue::new(demo_ripples.get_untracked());
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_live = Memo::new(move |_| {
        let is_still = should_reduce_motion.get();
        is_active.get() && !is_still
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = canvas.get() else {
            return;
        };
        let Some(host) = element.parent_element() else {
            return;
        };
        let previous = engine.try_update_value(Option::take);
        drop(previous);
        let created = create_glyph_field(element, host);
        set_live_of(&created, is_live.get_untracked());
        aim_demo_of(&created, demo_lens.get_untracked());
        engine.set_value(created);
    });
    Effect::new(move |_| {
        let live = is_live.get();
        let _ = engine.try_with_value(|found| set_live_of(found, live));
    });
    Effect::new(move |_| {
        let point = demo_lens.get();
        let _ = engine.try_with_value(|found| aim_demo_of(found, point));
    });
    Effect::new(move |_| {
        let ripples = demo_ripples.get();
        let seen = seen_ripples.get_value();
        seen_ripples.set_value(ripples);
        let has_new_ripple = ripples > seen;
        if !has_new_ripple {
            return;
        }
        let _ = engine.try_with_value(ripple_demo_of);
    });
    on_cleanup(move || {
        let ended = engine.try_update_value(Option::take);
        drop(ended);
    });
    view! {
        <canvas
            node_ref=canvas
            aria-hidden="true"
            class="text-muted-foreground pointer-events-none absolute inset-0 size-full font-mono"
        ></canvas>
    }
}
