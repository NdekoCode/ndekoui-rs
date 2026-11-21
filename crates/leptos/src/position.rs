//! Anchored positioning for Leptos: reads the page as floating-ui 1.8.0's
//! DOM platform does, places a positioner next to its anchor with
//! `ndekoui_core::position`, and places it again while both are in the
//! page, as Base UI's positioner does with floating-ui's `autoUpdate`.
//!
//! ```ignore
//! let anchored = use_anchor_position(PositionerOptions {
//!     side: Side::Top,
//!     side_offset: 8.0,
//!     ..PositionerOptions::default()
//! });
//! view! {
//!     <button node_ref=anchored.anchor_node()>"Save"</button>
//!     <div
//!         node_ref=anchored.positioner_node()
//!         style=move || anchored.positioner_style()
//!         data-side=move || anchored.side().as_str()
//!     >
//!         <div node_ref=anchored.arrow_node() style=move || anchored.arrow_style()></div>
//!     </div>
//! }
//! ```
//!
//! A part whose anchor changes, such as a tooltip shared by several
//! triggers, hands the new anchor to [`AnchorPosition::set_anchor`].

mod auto_update;
mod platform;

use std::rc::Rc;

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
pub use ndekoui_core::position::{
    Align, AlignAvoidance, CollisionAvoidance, DROPDOWN_COLLISION_AVOIDANCE, FallbackAxisSide,
    POPUP_COLLISION_AVOIDANCE, PhysicalSide, Position, PositionerOptions, Side, SideAvoidance,
    Sides, UNPLACED_POSITIONER_STYLE,
};
use ndekoui_core::position::{PositionRun, PositionerVars, RunStep};
use web_sys::{CssStyleDeclaration, Element, HtmlElement};

use auto_update::{AutoUpdate, auto_update};
use platform::Page;

/// The arrow's style before the first placement: Base UI's arrow sits at
/// the positioner's corner until then.
const UNPLACED_ARROW_STYLE: &str = "position: absolute;";

/// Reads the page and places `positioner` next to `anchor`. The variables
/// the placement sets go on the positioner while it runs, so a positioner
/// sized by them is measured again; the result's styles draw it. `None`
/// without a page.
pub fn place(
    options: PositionerOptions,
    anchor: &Element,
    positioner: &Element,
    arrow: Option<&Element>,
) -> Option<Position> {
    let page = Page::current()?;
    let html_element = positioner.dyn_ref::<HtmlElement>()?;
    let style = html_element.style();
    let mut measures = page.measure(anchor, positioner, arrow);
    let mut run = PositionRun::new(options, measures);
    loop {
        let step = run.step();
        let vars = match step {
            RunStep::Apply(vars) => vars,
            RunStep::Done(position) => return Some(position),
        };
        let has_changed = set_vars(&style, &vars);
        if has_changed {
            measures = page.measure(anchor, positioner, arrow);
        }
        run.resume(measures);
    }
}

/// Sets the variables the positioner does not carry yet. Gives whether
/// one changed.
fn set_vars(style: &CssStyleDeclaration, vars: &PositionerVars) -> bool {
    let mut has_changed = false;
    for (name, value) in vars.properties() {
        let current = style.get_property_value(name).unwrap_or_default();
        let is_same = current == value;
        if is_same {
            continue;
        }
        let _ = style.set_property(name, &value);
        has_changed = true;
    }
    has_changed
}

/// An element a placement reads, whatever its tag: give it to the
/// element's `node_ref`.
#[derive(Clone, Copy)]
pub struct PositionNode {
    element: RwSignal<Option<Element>, LocalStorage>,
}

impl<E: ElementType> NodeRefContainer<E> for PositionNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
    }
}

/// A positioner placed next to its anchor while both are in the page.
#[derive(Clone, Copy)]
pub struct AnchorPosition {
    options: Signal<PositionerOptions>,
    anchor: RwSignal<Option<Element>, LocalStorage>,
    positioner: RwSignal<Option<Element>, LocalStorage>,
    arrow: RwSignal<Option<Element>, LocalStorage>,
    position: RwSignal<Option<Position>>,
}

impl AnchorPosition {
    /// The anchor, for its `node_ref`.
    pub fn anchor_node(&self) -> PositionNode {
        PositionNode {
            element: self.anchor,
        }
    }

    /// The positioner, for its `node_ref`.
    pub fn positioner_node(&self) -> PositionNode {
        PositionNode {
            element: self.positioner,
        }
    }

    /// The arrow, for its `node_ref`.
    pub fn arrow_node(&self) -> PositionNode {
        PositionNode {
            element: self.arrow,
        }
    }

    /// The positioner's element, once in the page.
    pub fn positioner(&self) -> Option<Element> {
        self.positioner.get()
    }

    /// Anchors the positioner to another element.
    pub fn set_anchor(&self, anchor: Option<Element>) {
        self.anchor.set(anchor);
    }

    /// The last placement, once there is one.
    pub fn position(&self) -> Option<Position> {
        self.position.get()
    }

    /// Whether the positioner has been placed: Base UI's `isPositioned`.
    pub fn is_positioned(&self) -> bool {
        self.position.with(Option::is_some)
    }

    /// The positioner's inline style: unplaced until the first placement.
    pub fn positioner_style(&self) -> String {
        self.position.with(|position| match position {
            Some(placed) => placed.positioner_style(),
            None => UNPLACED_POSITIONER_STYLE.to_string(),
        })
    }

    /// The arrow's inline style.
    pub fn arrow_style(&self) -> String {
        self.position.with(|position| match position {
            Some(placed) => placed.arrow.style(),
            None => UNPLACED_ARROW_STYLE.to_string(),
        })
    }

    /// The side Base UI reports in `data-side`: the one asked for until the
    /// first placement.
    pub fn side(&self) -> Side {
        let placed = self
            .position
            .with(|position| position.as_ref().map(|found| found.side));
        placed.unwrap_or_else(|| self.options.with(|options| options.side))
    }

    /// The alignment Base UI reports in `data-align`.
    pub fn align(&self) -> Align {
        let placed = self
            .position
            .with(|position| position.as_ref().map(|found| found.align));
        placed.unwrap_or_else(|| self.options.with(|options| options.align))
    }

    /// Whether the anchor is out of view: Base UI's `data-anchor-hidden`.
    pub fn anchor_hidden(&self) -> bool {
        self.position
            .with(|position| position.as_ref().is_some_and(|found| found.anchor_hidden))
    }

    /// Whether the arrow sits off the popup's centre: Base UI's
    /// `data-uncentered`.
    pub fn arrow_uncentered(&self) -> bool {
        self.position.with(|position| {
            position
                .as_ref()
                .is_some_and(|found| found.arrow.is_uncentered())
        })
    }

    /// Places the positioner now.
    pub fn update(&self) {
        let anchor = self.anchor.get_untracked();
        let positioner = self.positioner.get_untracked();
        let arrow = self.arrow.get_untracked();
        let (Some(anchor), Some(positioner)) = (anchor, positioner) else {
            return;
        };
        let options = self.options.get_untracked();
        let placed = place(options, &anchor, &positioner, arrow.as_ref());
        if placed.is_some() {
            self.position.set(placed);
        }
    }
}

/// Places a positioner next to its anchor while both are in the page, and
/// again whenever the page scrolls or resizes, the anchor or the
/// positioner changes size, the anchor moves, or the options change. Call
/// it in the part that draws the positioner: a positioner drawn again
/// starts unplaced, as Base UI's does.
pub fn use_anchor_position(options: impl Into<Signal<PositionerOptions>>) -> AnchorPosition {
    let anchored = AnchorPosition {
        options: options.into(),
        anchor: RwSignal::new_local(None),
        positioner: RwSignal::new_local(None),
        arrow: RwSignal::new_local(None),
        position: RwSignal::new(None),
    };
    let tracking: StoredValue<Option<AutoUpdate>, LocalStorage> = StoredValue::new_local(None);
    Effect::new(move |_| {
        let anchor = anchored.anchor.get();
        let positioner = anchored.positioner.get();
        anchored.arrow.track();
        anchored.options.track();
        tracking.set_value(None);
        let (Some(anchor), Some(positioner)) = (anchor, positioner) else {
            return;
        };
        let update: Rc<dyn Fn()> = Rc::new(move || anchored.update());
        let started = auto_update(&anchor, &positioner, update);
        tracking.set_value(started);
    });
    anchored
}
