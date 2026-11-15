//! The stage an item stands on, as `app/_site/preview-stage.tsx` sets it:
//! the item is centred on first paint, then its top edge is anchored, so an
//! item that grows or shrinks extends downwards instead of re-centring, and
//! nothing above the change moves. The anchor is only recomputed when the
//! stage changes width, because the layout of the whole row changes with it.
//!
//! The stage and its content report their sizes through `onresize`, and a
//! short `document::eval` measures the anchor, so the stage works the same
//! where Dioxus runs Rust outside the webview.
//!
//! Off screen, the stage holds the loops of its item
//! (`site/offscreen_pause.rs`). ndekoui's stage also stops the live clocks of
//! its item there, through the `ClockGate` of its live duration primitive,
//! which comes with that primitive.

use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::core::Task;
use dioxus::html::geometry::PixelsSize;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::time::wait_ms;

use super::offscreen_pause::{offscreen_attribute_of, use_offscreen_pause};

const STAGE: &str = "relative flex min-w-0 flex-col overflow-x-auto";

const CONTENT: &str = "flex w-full justify-center-safe";

/// Measures how far below its stage's padding the content with the id it
/// receives sits. It waits a frame after the stage centres the content, so
/// the page shows the centred layout, and sends `null` when the content is
/// gone.
const MEASURE_TOP_OFFSET: &str = r#"
const contentId = await dioxus.recv();
await new Promise((resolve) => requestAnimationFrame(resolve));
const content = document.getElementById(contentId);
let offset = null;
if (content !== null) {
  const stageStyle = window.getComputedStyle(content.parentElement);
  const paddingTop = parseFloat(stageStyle.paddingTop);
  const contentTop = content.offsetTop - paddingTop;
  offset = Math.max(contentTop, 0);
}
dioxus.send(offset);
"#;

/// Counts the stages drawn, so the content of each has an id of its own.
static NEXT_STAGE_NUMBER: AtomicUsize = AtomicUsize::new(0);

fn next_content_id() -> String {
    let stage_number = NEXT_STAGE_NUMBER.fetch_add(1, Ordering::Relaxed);
    format!("ndekoui-stage-{stage_number}")
}

fn stage_alignment_of(is_anchored: bool) -> &'static str {
    if is_anchored {
        return "justify-start";
    }
    "justify-center"
}

fn margin_top_of(top_offset: Option<f64>) -> Option<String> {
    let offset = top_offset?;
    Some(format!("{offset}px"))
}

/// Whether the stage's new size calls for centring the content again. The
/// first size it reports is where it starts.
fn should_recentre(
    previous: Option<PixelsSize>,
    size: PixelsSize,
    recentres_on_height: bool,
) -> bool {
    let Some(previous) = previous else {
        return false;
    };
    let has_width_changed = size.width != previous.width;
    let has_height_changed = size.height != previous.height;
    let should_follow_height = recentres_on_height && has_height_changed;
    has_width_changed || should_follow_height
}

/// How far below the stage's padding the centred content sits, or `None`
/// when the content is gone.
async fn measure_top_offset(content_id: String) -> Option<f64> {
    let mut measure = document::eval(MEASURE_TOP_OFFSET);
    measure.send(content_id).ok()?;
    let offset = measure.recv::<Option<f64>>().await;
    offset.ok()?
}

#[component]
pub fn PreviewStage(
    #[props(into)] class: String,
    /// A stage whose height follows the window centres again when the window
    /// changes its height.
    #[props(default)]
    recentres_on_height: bool,
    /// For this long after it appears, the stage centres its content again
    /// each time the content changes size.
    #[props(default)]
    settle_ms: u64,
    children: Element,
) -> Element {
    let content_id = use_hook(next_content_id);
    let offscreen_pause = use_offscreen_pause();
    let mut top_offset = use_signal(|| None::<f64>);
    let mut last_stage_size = use_hook(|| CopyValue::new(None::<PixelsSize>));
    let mut is_settling = use_hook(|| CopyValue::new(settle_ms > 0));
    let mut measuring = use_hook(|| CopyValue::new(None::<Task>));

    use_hook(move || {
        let settles = is_settling.cloned();
        if !settles {
            return None;
        }
        let settle = async move {
            wait_ms(settle_ms).await;
            is_settling.set(false);
        };
        Some(spawn(settle))
    });

    // Anchors the content where it sits while centred. Only the latest
    // measure counts.
    let measured_id = content_id.clone();
    use_effect(move || {
        let is_anchored = top_offset.read().is_some();
        if is_anchored {
            return;
        }
        let previous = measuring.take();
        if let Some(previous) = previous {
            previous.cancel();
        }
        let content_id = measured_id.clone();
        let anchor = async move {
            let offset = measure_top_offset(content_id).await;
            let Some(offset) = offset else {
                return;
            };
            top_offset.set(Some(offset));
        };
        let task = spawn(anchor);
        measuring.set(Some(task));
    });

    let follow_stage_size = move |event: ResizeEvent| {
        let Ok(size) = event.get_content_box_size() else {
            return;
        };
        let previous = last_stage_size.replace(Some(size));
        let recentres = should_recentre(previous, size, recentres_on_height);
        if !recentres {
            return;
        }
        top_offset.set(None);
    };
    let recentre_while_settling = move |_: ResizeEvent| {
        let settling = is_settling.cloned();
        if !settling {
            return;
        }
        top_offset.set(None);
    };

    let offset = top_offset.cloned();
    let is_anchored = offset.is_some();
    let alignment = stage_alignment_of(is_anchored);
    let stage_class = cn(&[STAGE, alignment, &class]);
    let margin_top = margin_top_of(offset);
    let is_in_view = offscreen_pause.is_in_view.cloned();
    let offscreen = offscreen_attribute_of(is_in_view);
    let stage_id = offscreen_pause.region_id;
    rsx! {
        div {
            id: "{stage_id}",
            "data-offscreen": offscreen,
            class: "{stage_class}",
            onresize: follow_stage_size,
            div {
                id: "{content_id}",
                class: CONTENT,
                margin_top,
                onresize: recentre_while_settling,
                {children}
            }
        }
    }
}
