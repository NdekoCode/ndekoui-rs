//! Base UI's internal backdrop for Leptos: the fixed, transparent layer a
//! modal menu, select or popover draws under its popup, so a press outside
//! the popup lands on it rather than on the page. The trigger is cut out of
//! it, so a press on the trigger still reaches the trigger.
//!
//! ```ignore
//! view! {
//!     <InternalBackdrop inert=closing cutout=trigger/>
//! }
//! ```

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use web_sys::Element;

const PRESENTATION: &str = "presentation";
const PRESENT: &str = "";
const STYLE: &str = "position:fixed;inset:0;user-select:none;-webkit-user-select:none";

/// The element a part reads the backdrop's node into.
type ElementSignal = RwSignal<Option<Element>, LocalStorage>;

/// The backdrop's node, loaded into the caller's signal.
#[derive(Clone, Copy)]
struct BackdropNode {
    element: Option<ElementSignal>,
}

impl<E: ElementType> NodeRefContainer<E> for BackdropNode {
    fn load(self, element: &Element) {
        let Some(signal) = self.element else {
            return;
        };
        let loaded = element.clone();
        signal.set(Some(loaded));
    }
}

/// The transparent layer that catches presses outside a modal popup, as
/// Base UI's `InternalBackdrop`. It covers the viewport but for `cutout`,
/// measured as the backdrop draws, and lets presses through while `inert`,
/// as it does while its popup closes.
#[component]
pub fn InternalBackdrop(
    /// Whether presses go through the backdrop, while its popup closes.
    #[prop(into)]
    inert: Signal<bool>,
    /// The element left uncovered, the popup's trigger.
    #[prop(optional)]
    cutout: Option<Signal<Option<Element>, LocalStorage>>,
    /// Receives the backdrop's element, for a part that checks presses on
    /// it.
    #[prop(optional)]
    element: Option<ElementSignal>,
) -> impl IntoView {
    let inert_value = move || {
        let is_inert = inert.get();
        is_inert.then_some(PRESENT)
    };
    let style = move || {
        // Measured again as the popup opens or closes, as React draws the
        // backdrop again with its positioner.
        inert.track();
        let cut = cutout.and_then(|cutout| cutout.get());
        backdrop_style(cut.as_ref())
    };
    let node = BackdropNode { element };
    view! {
        <div
            node_ref=node
            role=PRESENTATION
            data-base-ui-inert=PRESENT
            inert=inert_value
            style=style
        ></div>
    }
}

/// The backdrop's style: fixed over the viewport, with `cutout`'s box cut
/// out by a `clip-path` polygon that walks the viewport, then the box.
fn backdrop_style(cutout: Option<&Element>) -> String {
    let Some(cutout) = cutout else {
        return STYLE.to_string();
    };
    let rect = cutout.get_bounding_client_rect();
    let left = pixels(rect.left());
    let top = pixels(rect.top());
    let right = pixels(rect.right());
    let bottom = pixels(rect.bottom());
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
