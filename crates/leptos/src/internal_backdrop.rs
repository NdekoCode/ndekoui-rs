use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use web_sys::Element;

const PRESENTATION: &str = "presentation";
const PRESENT: &str = "";
const STYLE: &str = "position:fixed;inset:0;user-select:none;-webkit-user-select:none";

type ElementSignal = RwSignal<Option<Element>, LocalStorage>;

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

#[component]
pub fn InternalBackdrop(
    #[prop(into)] inert: Signal<bool>,
    #[prop(optional)] cutout: Option<Signal<Option<Element>, LocalStorage>>,
    #[prop(optional)] element: Option<ElementSignal>,
) -> impl IntoView {
    let inert_value = move || {
        let is_inert = inert.get();
        is_inert.then_some(PRESENT)
    };
    let style = move || {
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

fn pixels(value: f64) -> String {
    let unsigned_zero = value + 0.0;
    format!("{unsigned_zero}px")
}
