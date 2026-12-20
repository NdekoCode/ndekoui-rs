//! The morph for Dioxus: an element that turns into another while both are
//! in the page, as motion's `layoutId` turns a card into a dialog and back.
//!
//! ```ignore
//! // In the component around both, which hands it to them as a context:
//! let group = use_morph_group(is_open, transition, MorphSwap::Crossfade);
//! use_context_provider(|| group);
//! // On the card, then on the dialog a condition shows:
//! let card = use_morph(MorphOptions::source("frame"));
//! let dialog = use_morph(MorphOptions::layer("frame"));
//! rsx! {
//!     div {
//!         "data-ndekoui-morph": dialog.mark(),
//!         onmounted: move |_| dialog.on_mounted(),
//!     }
//! }
//! ```
//!
//! The dialog has to stay in the page for the length of the transition
//! once the group is closed: a presence whose exit lasts as long keeps it.
//! A script measures and moves the elements, since Dioxus desktop and
//! mobile run Rust outside the webview. The moves run with the Web
//! Animations API, so inline styles stay the render's.
//!
//! Ported from `motion-dom` 14.9.1, MIT License, Copyright (c) 2024 Motion
//! B.V. THIRD_PARTY_NOTICES.md holds the full notice.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::motion::{MorphShadow, Transition, morph_course};

/// The script that plays a morph, with its slots.
const PLAY: &str = include_str!("morph.js");
const GROUP_SLOT: &str = "__GROUP__";
const OPEN_SLOT: &str = "__OPEN__";
const CUT_SLOT: &str = "__CUT__";
const MILLISECONDS_SLOT: &str = "__MILLISECONDS__";
const PROGRESS_SLOT: &str = "__PROGRESS__";

/// The number of the next group.
static NEXT_GROUP: AtomicU64 = AtomicU64::new(0);

fn next_group_number() -> u64 {
    NEXT_GROUP.fetch_add(1, Ordering::Relaxed)
}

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

impl MorphSide {
    fn as_str(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Layer => "layer",
        }
    }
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

/// The elements that turn into each other.
#[derive(Clone, Copy, PartialEq)]
pub struct MorphGroup {
    number: u64,
    is_open: CopyValue<bool>,
    transition: CopyValue<Transition>,
    swap: MorphSwap,
}

impl MorphGroup {
    /// Sends the group's elements to the side that leads now. The page
    /// plays it once for all that ask in the same change.
    fn play(self) {
        let transition = *self.transition.peek();
        let is_open = *self.is_open.peek();
        let is_cut = self.swap == MorphSwap::Cut;
        let course = morph_course(&transition);
        let points: Vec<String> = course.progress.iter().map(f64::to_string).collect();
        let progress = points.join(",");
        let script = PLAY.replace(GROUP_SLOT, &self.number.to_string());
        let script = script.replace(OPEN_SLOT, &is_open.to_string());
        let script = script.replace(CUT_SLOT, &is_cut.to_string());
        let script = script.replace(MILLISECONDS_SLOT, &course.milliseconds.to_string());
        let script = script.replace(PROGRESS_SLOT, &format!("[{progress}]"));
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&script);
    }
}

/// Starts a group, to hand to the elements drawn below as a context: they
/// go from the source to the layer when `is_open` turns true, and back when
/// it turns false. Call it on every render.
pub fn use_morph_group(is_open: bool, transition: Transition, swap: MorphSwap) -> MorphGroup {
    let number = use_hook(next_group_number);
    let mut latest_open = use_hook(|| CopyValue::new(is_open));
    let mut latest_transition = use_hook(|| CopyValue::new(transition));
    latest_open.set(is_open);
    latest_transition.set(transition);
    let group = MorphGroup {
        number,
        is_open: latest_open,
        transition: latest_transition,
        swap,
    };
    let mut played = use_hook(|| CopyValue::new(is_open));
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&is_open,), move |(is_open,)| {
        let was_open = *played.peek();
        if was_open == is_open {
            return;
        }
        played.set(is_open);
        group.play();
    });
    use_effect(follow);
    group
}

/// An element of a morph.
#[derive(Clone, Copy, PartialEq)]
pub struct Morph {
    mark: CopyValue<Option<String>>,
    is_mounted: Signal<bool>,
}

impl Morph {
    /// The value of the element's `data-ndekoui-morph` attribute. It comes
    /// once the element has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        self.mark.cloned()
    }

    /// Call it from the element's `onmounted`.
    pub fn on_mounted(&self) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

/// Adds the element that writes the answer's mark to the group above it.
/// Without a group the element stays still.
pub fn use_morph(options: MorphOptions) -> Morph {
    let group = use_hook(try_consume_context::<MorphGroup>);
    let is_mounted = use_signal(|| false);
    let is_layer = options.side == MorphSide::Layer;
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        let arrives = has_mounted && is_layer;
        if !arrives {
            return;
        }
        if let Some(group) = group {
            group.play();
        }
    });
    let mut mark = use_hook(|| CopyValue::new(None));
    mark.set(group.map(|group| mark_of(group.number, &options)));
    Morph { mark, is_mounted }
}

/// What the script reads: group, side, size, shadow and name.
fn mark_of(group: u64, options: &MorphOptions) -> String {
    let side = options.side.as_str();
    let size = size_text(options.keeps_size);
    let shadow = options.shadow.map(shadow_text).unwrap_or_default();
    let name = options.name.as_deref().unwrap_or_default();
    format!("{group}|{side}|{size}|{shadow}|{name}")
}

fn size_text(keeps_size: bool) -> &'static str {
    if keeps_size {
        return "own";
    }
    "shared"
}

fn shadow_text(shadow: MorphShadow) -> String {
    let MorphShadow {
        x,
        y,
        blur,
        spread,
        color,
    } = shadow;
    format!("{x} {y} {blur} {spread} {color}")
}
