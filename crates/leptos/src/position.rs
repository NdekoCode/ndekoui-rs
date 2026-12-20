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

const UNPLACED_ARROW_STYLE: &str = "position: absolute;";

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

#[derive(Clone, Copy)]
pub struct AnchorPosition {
    options: Signal<PositionerOptions>,
    anchor: RwSignal<Option<Element>, LocalStorage>,
    positioner: RwSignal<Option<Element>, LocalStorage>,
    arrow: RwSignal<Option<Element>, LocalStorage>,
    position: RwSignal<Option<Position>>,
}

impl AnchorPosition {
    pub fn anchor_node(&self) -> PositionNode {
        PositionNode {
            element: self.anchor,
        }
    }

    pub fn positioner_node(&self) -> PositionNode {
        PositionNode {
            element: self.positioner,
        }
    }

    pub fn arrow_node(&self) -> PositionNode {
        PositionNode {
            element: self.arrow,
        }
    }

    pub fn positioner(&self) -> Option<Element> {
        self.positioner.get()
    }

    pub fn set_anchor(&self, anchor: Option<Element>) {
        self.anchor.set(anchor);
    }

    pub fn position(&self) -> Option<Position> {
        self.position.get()
    }

    pub fn is_positioned(&self) -> bool {
        self.position.with(Option::is_some)
    }

    pub fn positioner_style(&self) -> String {
        self.position.with(|position| match position {
            Some(placed) => placed.positioner_style(),
            None => UNPLACED_POSITIONER_STYLE.to_string(),
        })
    }

    pub fn arrow_style(&self) -> String {
        self.position.with(|position| match position {
            Some(placed) => placed.arrow.style(),
            None => UNPLACED_ARROW_STYLE.to_string(),
        })
    }

    pub fn side(&self) -> Side {
        let placed = self
            .position
            .with(|position| position.as_ref().map(|found| found.side));
        placed.unwrap_or_else(|| self.options.with(|options| options.side))
    }

    pub fn align(&self) -> Align {
        let placed = self
            .position
            .with(|position| position.as_ref().map(|found| found.align));
        placed.unwrap_or_else(|| self.options.with(|options| options.align))
    }

    pub fn anchor_hidden(&self) -> bool {
        self.position
            .with(|position| position.as_ref().is_some_and(|found| found.anchor_hidden))
    }

    pub fn arrow_uncentered(&self) -> bool {
        self.position.with(|position| {
            position
                .as_ref()
                .is_some_and(|found| found.arrow.is_uncentered())
        })
    }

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
