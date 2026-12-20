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

static NEXT_MEMBER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MorphSwap {
    Crossfade,
    Cut,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MorphSide {
    Source,
    Layer,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MorphOptions {
    pub name: Option<String>,
    pub side: MorphSide,
    pub keeps_size: bool,
    pub shadow: Option<MorphShadow>,
}

impl MorphOptions {
    pub fn source(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            side: MorphSide::Source,
            keeps_size: false,
            shadow: None,
        }
    }

    pub fn layer(name: impl Into<String>) -> Self {
        Self {
            side: MorphSide::Layer,
            ..Self::source(name)
        }
    }
}

#[derive(Clone)]
struct Member {
    number: u64,
    options: MorphOptions,
    element: Element,
    is_placed: bool,
    animations: Vec<JsValue>,
}

#[derive(Clone, Copy)]
pub struct MorphGroup {
    open: Signal<bool>,
    transition: Signal<Transition>,
    swap: MorphSwap,
    members: StoredValue<Vec<Member>, LocalStorage>,
    is_scheduled: StoredValue<bool>,
}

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

#[derive(Clone, Copy)]
pub struct MorphNode {
    element: RwSignal<Option<Element>, LocalStorage>,
}

impl MorphNode {
    pub fn take(self, element: Element) {
        self.element.set(Some(element));
    }
}

impl<E: ElementType> NodeRefContainer<E> for MorphNode {
    fn load(self, element: &Element) {
        self.take(element.clone());
    }
}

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

fn play(members: &mut [Member], is_open: bool, swap: MorphSwap, course: &MorphCourse) {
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

fn is_hidden(members: &[Member], index: usize, is_open: bool) -> Option<bool> {
    counterpart_of(members, index)?;
    let is_leading = leads(&members[index], is_open);
    Some(!is_leading)
}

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
