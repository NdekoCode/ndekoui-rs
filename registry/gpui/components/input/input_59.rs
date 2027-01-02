use gpui::KeyDownEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    CubicBezier, LayoutSlide, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_layout_slide, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::combobox::{
    Combobox, ComboboxChip, ComboboxChipRemove, ComboboxChips, ComboboxInput, ComboboxInputGroup,
};
use crate::components::ui::label::Label;

const INITIAL_TAGS: [&str; 1] = ["Red"];

const CHIP_TRANSITION: Transition = Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const CHIP_EXIT_TRANSITION: Transition =
    Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const CHIP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.9),
    ..Target::NONE
};

const CHIP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: CHIP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: CHIP_HIDDEN,
    transition: CHIP_TRANSITION,
    delay: 0.0,
    exit_transition: CHIP_EXIT_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: CHIP_TRANSITION,
    delay: 0.0,
    exit_transition: CHIP_EXIT_TRANSITION,
    exit_delay: 0.0,
};

fn chip_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    CHIP_VARIANTS
}

fn has_tag(tags: &[String], candidate: &str) -> bool {
    let normalized = candidate.to_lowercase();
    tags.iter().any(|tag| tag.to_lowercase() == normalized)
}

fn initial_tags() -> Vec<String> {
    INITIAL_TAGS.map(String::from).to_vec()
}

pub struct Input59 {
    key: Key,
}

component!(Input59);
ndekoui_gpui::default_new!(Input59);

#[allow(dead_code)]
impl Input59 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input59 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let input_id = use_id(window, cx);
        let tags = use_signal(window, cx, initial_tags);
        let draft = use_signal(window, cx, String::new);
        let change_tags = {
            let tags = tags.clone();
            move |next: Vec<String>| tags.set(next)
        };
        let change_draft = {
            let draft = draft.clone();
            move |text: String| draft.set(text)
        };
        let handle_key_down = {
            let draft = draft.clone();
            let tags = tags.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if key == "Escape" {
                    draft.set(String::new());
                    return true;
                }
                if key != "Enter" {
                    return false;
                }
                if html::is_composing(&event) {
                    return false;
                }
                prevent_default();
                let typed = draft.peek().clone();
                let tag = typed.trim().to_string();
                draft.set(String::new());
                if tag.is_empty() {
                    return false;
                }
                let is_known = has_tag(&tags.peek(), &tag);
                if is_known {
                    return false;
                }
                tags.with_mut(|current| current.push(tag));
                false
            }
        };
        Combobox::new()
            .id(input_id.clone())
            .multiple(true)
            .open(false)
            .value(tags())
            .on_value_change(change_tags)
            .input_value(draft())
            .on_input_value_change(change_draft)
            .child(
                div()
                    .look(Look::new().flex().w_full().max_w_80().flex_col().gap_1p5())
                    .child(Label::new().r#for(input_id).child("Colors"))
                    .child(
                        ComboboxInputGroup::new().child(
                            ComboboxChips::new()
                                .look(Look::new().relative())
                                .children(TagChips::new(tags()).roots(window, cx))
                                .child(
                                    ComboboxInput::new()
                                        .placeholder("Add a tag")
                                        .on_key_down(Callback::new(handle_key_down)),
                                ),
                        ),
                    ),
            )
    }
}

struct TagChips {
    key: Key,
    tags: Vec<String>,
}

roots!(TagChips);

impl TagChips {
    #[track_caller]
    pub fn new(tags: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            tags,
        }
    }
}

impl RenderRoots for TagChips {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { tags, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let chip_motion = chip_variants_of(reduce);
        let layout = tags.join("\n");
        let slide = use_layout_slide(window, cx);
        slide.follow(&layout, &CHIP_TRANSITION, reduce);
        let rows = use_presence_list(
            window,
            cx,
            &tags,
            |tag: &String| tag.clone(),
            PresenceMode::PopLayout,
        );
        let chip_rows = rows.rows();
        Roots::new().children(chip_rows.into_iter().map(|row| {
            TagChip::new(row.presence, chip_motion, slide)
                .key(row.key.clone())
                .tag(row.item.clone())
        }))
    }
}

#[allow(dead_code)]
struct TagChip {
    key: Key,
    tag: String,
    presence: PresenceRow,
    motion: PresenceMotion,
    slide: LayoutSlide,
}

component!(TagChip);

#[allow(dead_code)]
impl TagChip {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion, slide: LayoutSlide) -> Self {
        Self {
            key: Key::here(),
            tag: String::new(),
            presence,
            motion,
            slide,
        }
    }

    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = tag.into();
        self
    }
}

impl RenderOnce for TagChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tag,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let remove_label = format!("Remove {tag}");
        ComboboxChip::new()
            .look(presence.look())
            .aria_label(tag.clone())
            .child(tag)
            .child(ComboboxChipRemove::new().aria_label(remove_label))
            .carried(presence)
    }
}
