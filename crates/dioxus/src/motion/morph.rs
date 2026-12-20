use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::motion::{MorphShadow, Transition, morph_course};

const PLAY: &str = include_str!("morph.js");
const GROUP_SLOT: &str = "__GROUP__";
const OPEN_SLOT: &str = "__OPEN__";
const CUT_SLOT: &str = "__CUT__";
const MILLISECONDS_SLOT: &str = "__MILLISECONDS__";
const PROGRESS_SLOT: &str = "__PROGRESS__";

static NEXT_GROUP: AtomicU64 = AtomicU64::new(0);

fn next_group_number() -> u64 {
    NEXT_GROUP.fetch_add(1, Ordering::Relaxed)
}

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

impl MorphSide {
    fn as_str(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Layer => "layer",
        }
    }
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

#[derive(Clone, Copy, PartialEq)]
pub struct MorphGroup {
    number: u64,
    is_open: CopyValue<bool>,
    transition: CopyValue<Transition>,
    swap: MorphSwap,
}

impl MorphGroup {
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
        let _ = document::eval(&script);
    }
}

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

#[derive(Clone, Copy, PartialEq)]
pub struct Morph {
    mark: CopyValue<Option<String>>,
    is_mounted: Signal<bool>,
}

impl Morph {
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        self.mark.cloned()
    }

    pub fn on_mounted(&self) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

pub fn use_morph(options: MorphOptions) -> Morph {
    let group = use_hook(try_consume_context::<MorphGroup>);
    let is_mounted = use_signal(|| false);
    let is_layer = options.side == MorphSide::Layer;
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
