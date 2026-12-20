//! The morph for Leptos: an element that turns into another while both are
//! in the page, as motion's `layoutId` turns a card into a dialog and back.
//!
//! ```ignore
//! // In the component around both, which hands it to them with `Provider`:
//! let group = use_morph_group(is_open, transition, MorphSwap::Crossfade);
//! // On the card, then on the dialog a condition shows:
//! let card = use_morph(MorphOptions::source("frame"));
//! let dialog = use_morph(MorphOptions::layer("frame"));
//! view! { <div node_ref=dialog></div> }
//! ```
//!
//! The dialog has to stay in the page for the length of the transition
//! once the group is closed: a presence whose exit lasts as long keeps it.
//! The moves run with the Web Animations API, so inline styles stay the
//! render's.

use std::cmp::Ordering as Order;
use std::sync::atomic::{AtomicU64, Ordering};

use js_sys::{Array, Object, Reflect};
use leptos::leptos_dom::helpers::queue_microtask;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::motion::{
    MorphCourse, MorphFade, MorphFrame, MorphPart, MorphPath, MorphShadow, PageBox, Transition,
    morph_course, morph_frames,
};
use web_sys::{Element, HtmlElement, Node};

use super::slide::method_of;
use super::travel::{page_box_of, set_number, set_text};

const CENTRE: &str = "50% 50%";
const RADIUS: &str = "border-top-left-radius";
const PIXELS: &str = "px";

/// The number of the next element of a group.
static NEXT_MEMBER: AtomicU64 = AtomicU64::new(0);

/// How the last element gives way to the new one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MorphSwap {
    /// One fades into the other.
    Crossfade,
    /// The last one hides at once, as `layoutCrossfade={false}`.
    Cut,
}

/// Which of the two places an element belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MorphSide {
    /// Always in the page, such as a card.
    Source,
    /// In the page while the group is open, such as a dialog.
    Layer,
}

/// What an element of a morph says about itself.
#[derive(Clone, Debug, PartialEq)]
pub struct MorphOptions {
    /// The name it shares with its counterpart, as a `layoutId`. Without
    /// one it only keeps its place beside the element around it.
    pub name: Option<String>,
    pub side: MorphSide,
    /// Whether it keeps its own size, as `layout='position'`.
    pub keeps_size: bool,
    /// The shadow of its inline style, which keeps its look on the way.
    pub shadow: Option<MorphShadow>,
}

impl MorphOptions {
    /// An element that is always in the page.
    pub fn source(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            side: MorphSide::Source,
            keeps_size: false,
            shadow: None,
        }
    }

    /// An element in the page while the group is open.
    pub fn layer(name: impl Into<String>) -> Self {
        Self {
            side: MorphSide::Layer,
            ..Self::source(name)
        }
    }
}

/// An element the page has, with what it plays.
#[derive(Clone)]
struct Member {
    number: u64,
    options: MorphOptions,
    element: Element,
    /// Whether a morph has already placed it.
    is_placed: bool,
    animations: Vec<JsValue>,
}

/// The elements that turn into each other.
#[derive(Clone, Copy)]
pub struct MorphGroup {
    open: Signal<bool>,
    transition: Signal<Transition>,
    swap: MorphSwap,
    members: StoredValue<Vec<Member>, LocalStorage>,
    is_scheduled: StoredValue<bool>,
}

/// Starts a group, to hand to the elements drawn below as a context: they
/// go from the source to the layer when `open` turns true, and back when it
/// turns false.
pub fn use_morph_group(
    open: impl Into<Signal<bool>>,
    transition: impl Into<Signal<Transition>>,
    swap: MorphSwap,
) -> MorphGroup {
    let group = MorphGroup {
        open: open.into(),
        transition: transition.into(),
        swap,
        members: StoredValue::new_local(Vec::new()),
        is_scheduled: StoredValue::new(false),
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |last: Option<bool>| {
        let is_open = group.open.get();
        let has_changed = last.is_some_and(|last| last != is_open);
        if has_changed {
            group.schedule();
        }
        is_open
    });
    group
}

/// What the `node_ref` of an element of a morph takes.
#[derive(Clone, Copy)]
pub struct MorphNode {
    element: RwSignal<Option<Element>, LocalStorage>,
}

impl MorphNode {
    /// Takes an element another component draws, such as a dialog's popup.
    pub fn take(self, element: Element) {
        self.element.set(Some(element));
    }
}

impl<E: ElementType> NodeRefContainer<E> for MorphNode {
    fn load(self, element: &Element) {
        self.take(element.clone());
    }
}

/// Adds the element that takes the answer as its `node_ref` to the group
/// above it. Without a group the element stays still.
pub fn use_morph(options: MorphOptions) -> MorphNode {
    let element = RwSignal::new_local(None);
    let node = MorphNode { element };
    let Some(group) = use_context::<MorphGroup>() else {
        return node;
    };
    let number = NEXT_MEMBER.fetch_add(1, Ordering::Relaxed);
    Effect::new(move |_| {
        let Some(element) = element.get() else {
            return;
        };
        group.remove(number);
        group.add(Member {
            number,
            options: options.clone(),
            element,
            is_placed: false,
            animations: Vec::new(),
        });
    });
    on_cleanup(move || group.remove(number));
    node
}

impl MorphGroup {
    fn add(self, member: Member) {
        let is_layer = member.options.side == MorphSide::Layer;
        self.members.update_value(|members| members.push(member));
        if is_layer {
            self.schedule();
        }
    }

    fn remove(self, number: u64) {
        let _ = self
            .members
            .try_update_value(|members| members.retain(|member| member.number != number));
    }

    /// Plays the morph once every element of this change is in the page,
    /// before the page is painted.
    fn schedule(self) {
        let is_scheduled = self.is_scheduled.get_value();
        if is_scheduled {
            return;
        }
        self.is_scheduled.set_value(true);
        queue_microtask(move || self.run());
    }

    fn run(self) {
        let was_scheduled = self.is_scheduled.try_set_value(false).is_none();
        if !was_scheduled {
            // The group has gone.
            return;
        }
        let is_open = self.open.get_untracked();
        let transition = self.transition.get_untracked();
        let reduces_motion = super::page_preference().get_untracked();
        let mut course = morph_course(&transition);
        if reduces_motion {
            course = morph_course(&Transition::Instant);
        }
        let swap = self.swap;
        self.members.update_value(|members| {
            members.retain(|member| member.element.is_connected());
            members.sort_by(page_order);
            play(members, is_open, swap, &course);
        });
    }
}

/// An element comes after the one around it.
fn page_order(first: &Member, second: &Member) -> Order {
    let position = first.element.compare_document_position(&second.element);
    let is_followed = position & Node::DOCUMENT_POSITION_FOLLOWING != 0;
    if is_followed {
        return Order::Less;
    }
    let is_preceded = position & Node::DOCUMENT_POSITION_PRECEDING != 0;
    if is_preceded {
        return Order::Greater;
    }
    Order::Equal
}

/// Sends every pair of `members` to the side that leads now.
fn play(members: &mut [Member], is_open: bool, swap: MorphSwap, course: &MorphCourse) {
    // Where the page draws each one now, before anything is cancelled.
    let drawn = boxes_of(members);
    for member in members.iter_mut() {
        cancel_all(member);
    }
    let layouts = boxes_of(members);
    let mut parts = Vec::with_capacity(members.len());
    let mut hidden = Vec::with_capacity(members.len());
    let mut moving = Vec::with_capacity(members.len());
    for index in 0..members.len() {
        let part = part_of(members, index, is_open, swap, &drawn, &layouts);
        let hides = is_hidden(members, index, is_open);
        let is_carried = has_paired_parent(members, index);
        moving.push(hides.is_some() || is_carried);
        parts.push(part);
        hidden.push(hides);
    }
    let frames = morph_frames(&parts, &course.progress);
    for (index, member) in members.iter_mut().enumerate() {
        let is_paired = hidden[index].is_some();
        member.is_placed = member.is_placed || is_paired;
        if hidden[index] == Some(true) {
            hide(member, swap);
        }
        if moving[index] {
            animate(member, &frames[index], course.milliseconds);
        }
    }
}

fn boxes_of(members: &[Member]) -> Vec<PageBox> {
    let elements = members.iter().map(|member| &member.element);
    elements.map(page_box_of).collect()
}

/// The element that shares this one's name on the other side.
fn counterpart_of(members: &[Member], index: usize) -> Option<usize> {
    let own = &members[index].options;
    let name = own.name.as_ref()?;
    members.iter().position(|member| {
        let has_name = member.options.name.as_ref() == Some(name);
        let is_across = member.options.side != own.side;
        has_name && is_across
    })
}

fn leads(member: &Member, is_open: bool) -> bool {
    let is_layer = member.options.side == MorphSide::Layer;
    is_layer == is_open
}

/// Whether the element gives way to its counterpart, or `None` for one that
/// has none.
fn is_hidden(members: &[Member], index: usize, is_open: bool) -> Option<bool> {
    counterpart_of(members, index)?;
    let is_leading = leads(&members[index], is_open);
    Some(!is_leading)
}

/// The nearest element of the group around this one.
fn parent_of(members: &[Member], index: usize) -> Option<usize> {
    let element = &members[index].element;
    let before = &members[..index];
    before.iter().rposition(|member| {
        let node: &Node = &member.element;
        node.contains(Some(element))
    })
}

fn part_of(
    members: &[Member],
    index: usize,
    is_open: bool,
    swap: MorphSwap,
    drawn: &[PageBox],
    layouts: &[PageBox],
) -> MorphPart {
    let member = &members[index];
    let layout = layouts[index];
    let parent = parent_of(members, index);
    let is_leading = leads(member, is_open);
    let still = MorphPart {
        layout,
        path: MorphPath::Beside,
        parent,
        fade: MorphFade::Still,
        radius: None,
        shadow: None,
    };
    let Some(other) = counterpart_of(members, index) else {
        if is_leading {
            return still;
        }
        // An element that leaves keeps its own place.
        return MorphPart {
            path: MorphPath::Between {
                from: layout,
                to: layout,
            },
            ..still
        };
    };
    let (lead, follower) = if_leading(is_leading, index, other);
    let layer = layer_of(members, index, other);
    let source = other_of(layer, index, other);
    // A layer that has been placed is drawn where the pair stands.
    let last = if_leading(members[layer].is_placed, layer, source).0;
    let to = layouts[lead];
    let mut from = drawn[last];
    if members[lead].options.keeps_size {
        from = PageBox {
            width: to.width,
            height: to.height,
            ..from
        };
    }
    let is_topmost = !has_paired_parent(members, index);
    let fade = fade_of(swap, is_topmost, is_leading);
    MorphPart {
        path: MorphPath::Between { from, to },
        fade,
        radius: radii_of(&members[follower].element, &members[lead].element),
        shadow: members[lead].options.shadow,
        ..still
    }
}

/// `first` before `second` when `is_first`, or the other way round.
fn if_leading(is_first: bool, first: usize, second: usize) -> (usize, usize) {
    if is_first {
        return (first, second);
    }
    (second, first)
}

fn layer_of(members: &[Member], index: usize, other: usize) -> usize {
    let is_layer = members[index].options.side == MorphSide::Layer;
    if_leading(is_layer, index, other).0
}

fn other_of(known: usize, index: usize, other: usize) -> usize {
    if_leading(known == index, other, index).0
}

fn has_paired_parent(members: &[Member], index: usize) -> bool {
    let mut around = parent_of(members, index);
    while let Some(parent) = around {
        let is_paired = counterpart_of(members, parent).is_some();
        if is_paired {
            return true;
        }
        around = parent_of(members, parent);
    }
    false
}

fn fade_of(swap: MorphSwap, is_topmost: bool, is_leading: bool) -> MorphFade {
    let fades = swap == MorphSwap::Crossfade && is_topmost;
    if !fades {
        return MorphFade::Still;
    }
    if is_leading {
        return MorphFade::In;
    }
    MorphFade::Out { from: 1.0 }
}

/// The corners of both ends, for elements whose inline style rounds them in
/// pixels.
fn radii_of(from: &Element, to: &Element) -> Option<(f64, f64)> {
    let first = radius_of(from);
    let last = radius_of(to);
    let has_radius = first.is_some() || last.is_some();
    has_radius.then(|| (first.unwrap_or_default(), last.unwrap_or_default()))
}

fn radius_of(element: &Element) -> Option<f64> {
    let html = element.dyn_ref::<HtmlElement>()?;
    let style = HtmlElement::style(html);
    let value = style.get_property_value(RADIUS).ok()?;
    let number = value.strip_suffix(PIXELS)?;
    number.parse().ok()
}

/// Hides an element that gave way, for as long as its counterpart leads.
fn hide(member: &mut Member, swap: MorphSwap) {
    let frame = Object::new();
    set_text(&frame, "pointerEvents", "none");
    match swap {
        MorphSwap::Crossfade => set_text(&frame, "opacity", "0"),
        MorphSwap::Cut => set_text(&frame, "visibility", "hidden"),
    }
    let frames = Array::of2(&frame, &frame);
    let options = Object::new();
    set_number(&options, "duration", 0.0);
    set_text(&options, "fill", "forwards");
    start(member, &frames, &options);
}

fn animate(member: &mut Member, frames: &[MorphFrame], milliseconds: f64) {
    if frames.is_empty() {
        return;
    }
    let keyframes = Array::new();
    for frame in frames {
        keyframes.push(&keyframe_of(frame));
    }
    let options = Object::new();
    set_number(&options, "duration", milliseconds);
    start(member, &keyframes, &options);
}

fn keyframe_of(frame: &MorphFrame) -> Object {
    let keyframe = Object::new();
    set_text(&keyframe, "transform", &frame.transform);
    set_text(&keyframe, "transformOrigin", CENTRE);
    if let Some(opacity) = frame.opacity {
        set_number(&keyframe, "opacity", opacity);
    }
    if let Some(radius) = &frame.border_radius {
        set_text(&keyframe, "borderRadius", radius);
    }
    if let Some(shadow) = &frame.box_shadow {
        set_text(&keyframe, "boxShadow", shadow);
    }
    keyframe
}

/// Plays `keyframes`, unless the engine has no Web Animations API: the
/// element then shows at its place at once.
fn start(member: &mut Member, keyframes: &Array, options: &Object) {
    let Some(method) = method_of(&member.element, "animate") else {
        return;
    };
    let played = method.call2(&member.element, keyframes, options);
    if let Ok(animation) = played {
        member.animations.push(animation);
    }
}

fn cancel_all(member: &mut Member) {
    for animation in member.animations.drain(..) {
        let key = JsValue::from_str("cancel");
        let found = Reflect::get(&animation, &key);
        let method = found.ok().and_then(|found| found.dyn_into().ok());
        let Some(method): Option<js_sys::Function> = method else {
            continue;
        };
        let _ = method.call0(&animation);
    }
}
