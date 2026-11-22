//! Base UI's internal backdrop for Dioxus: the fixed, transparent layer a
//! modal menu, select or popover draws under its popup, so a press outside
//! the popup lands on it rather than on the page. The trigger is cut out of
//! it, so a press on the trigger still reaches the trigger.
//!
//! ```ignore
//! rsx! {
//!     InternalBackdrop { inert: !is_open, cutout_id: trigger_id }
//! }
//! ```
//!
//! A script measures the trigger, since Dioxus desktop and mobile run Rust
//! outside the webview: the backdrop covers the whole viewport until it
//! answers.

use dioxus::prelude::*;
use serde::Deserialize;

const PRESENTATION: &str = "presentation";
const PRESENT: &str = "";
const STYLE: &str = "position:fixed;inset:0;user-select:none;-webkit-user-select:none";

/// Sends the box of the element of an id, or null when the page has none.
const MEASURE: &str = r#"
const id = await dioxus.recv();
const element = document.getElementById(id);
if (element) {
  const rect = element.getBoundingClientRect();
  dioxus.send({ left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom });
} else {
  dioxus.send(null);
}
"#;

/// The box of the element left uncovered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
struct CutoutBox {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

/// The transparent layer that catches presses outside a modal popup, as
/// Base UI's `InternalBackdrop`. It covers the viewport but for the element
/// of `cutout_id`, measured as the backdrop draws and as `inert` changes,
/// and lets presses through while `inert`, as it does while its popup
/// closes.
#[component]
pub fn InternalBackdrop(
    /// Whether presses go through the backdrop, while its popup closes.
    inert: bool,
    /// The id of the element left uncovered, the popup's trigger.
    #[props(into)]
    cutout_id: Option<String>,
    /// The backdrop's id, for a part that checks presses on it.
    #[props(into)]
    id: Option<String>,
) -> Element {
    let mut cutout = use_signal(|| None::<CutoutBox>);
    // Measured again as the popup opens or closes, as React draws the
    // backdrop again with its positioner. Effects run once the page has
    // the render, and never on the server.
    let measure = use_reactive((&inert, &cutout_id), move |(_inert, cutout_id)| {
        let Some(cutout_id) = cutout_id else {
            cutout.set(None);
            return;
        };
        spawn(async move {
            let mut script = document::eval(MEASURE);
            let _ = script.send(cutout_id);
            let measured = script.recv::<Option<CutoutBox>>().await;
            let Ok(measured) = measured else {
                return;
            };
            cutout.set(measured);
        });
    });
    use_effect(measure);
    let inert_value = inert.then_some(PRESENT);
    let measured = cutout();
    let style = backdrop_style(measured);
    rsx! {
        div {
            id,
            role: PRESENTATION,
            "data-base-ui-inert": PRESENT,
            "inert": inert_value,
            style,
        }
    }
}

/// The backdrop's style: fixed over the viewport, with the cutout's box
/// cut out by a `clip-path` polygon that walks the viewport, then the box.
fn backdrop_style(cutout: Option<CutoutBox>) -> String {
    let Some(cutout) = cutout else {
        return STYLE.to_string();
    };
    let left = pixels(cutout.left);
    let top = pixels(cutout.top);
    let right = pixels(cutout.right);
    let bottom = pixels(cutout.bottom);
    let viewport = "0% 0%,100% 0%,100% 100%,0% 100%,0% 0%";
    let hole = format!("{left} {top},{left} {bottom},{right} {bottom},{right} {top},{left} {top}");
    format!("{STYLE};clip-path:polygon({viewport},{hole})")
}

/// A length in pixels, printed as JavaScript prints the number.
fn pixels(value: f64) -> String {
    // Adding zero turns -0 into 0, which JavaScript prints as "0".
    let unsigned_zero = value + 0.0;
    format!("{unsigned_zero}px")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_the_viewport_without_a_cutout() {
        let style = backdrop_style(None);
        assert_eq!(style, STYLE);
    }

    #[test]
    fn cuts_the_trigger_out() {
        let cutout = CutoutBox {
            left: 10.0,
            top: 20.5,
            right: 46.0,
            bottom: 56.5,
        };
        let style = backdrop_style(Some(cutout));
        let expected = "position:fixed;inset:0;user-select:none;-webkit-user-select:none;clip-path:polygon(0% 0%,100% 0%,100% 100%,0% 100%,0% 0%,10px 20.5px,10px 56.5px,46px 56.5px,46px 20.5px,10px 20.5px)";
        assert_eq!(style, expected);
    }
}
