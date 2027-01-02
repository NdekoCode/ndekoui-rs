use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::ui::chip::Chip;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const INITIAL_TAGS: [&str; 3] = ["Sport", "Coding", "Travel"];

const LIST_TRANSITION: Transition = Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const EXIT_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const TAG_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.8),
    ..Target::NONE
};

const TAG_VARIANTS: PresenceMotion = PresenceMotion {
    initial: TAG_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: TAG_HIDDEN,
    transition: LIST_TRANSITION,
    delay: 0.0,
    exit_transition: EXIT_TRANSITION,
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
    transition: LIST_TRANSITION,
    delay: 0.0,
    exit_transition: EXIT_TRANSITION,
    exit_delay: 0.0,
};

fn remove_button_look() -> Look {
    Look::new()
        .flex()
        .size_5()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .opacity(0.7)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .hover(|look| look.opacity(1.0))
        .focus_visible(|look| look.ring(px(2.0), theme().ring.opacity(0.5)).opacity(1.0))
}

fn tag_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    TAG_VARIANTS
}

fn has_tag(tags: &[String], candidate: &str) -> bool {
    let normalized = candidate.to_lowercase();
    tags.iter().any(|tag| tag.to_lowercase() == normalized)
}

fn initial_tags() -> Vec<String> {
    INITIAL_TAGS.map(String::from).to_vec()
}

pub struct Input58 {
    key: Key,
}

component!(Input58);
ndekoui_gpui::default_new!(Input58);

#[allow(dead_code)]
impl Input58 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input58 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let input_ref = use_signal(window, cx, || None::<FocusHandle>);
        let tags = use_signal(window, cx, initial_tags);
        let draft = use_signal(window, cx, String::new);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let tag_motion = tag_variants_of(reduce);
        let current = tags();
        let layout = current.join("\n");
        let slide = use_layout_slide(window, cx);
        slide.follow(&layout, &LIST_TRANSITION, reduce);
        let rows = use_presence_list(
            window,
            cx,
            &current,
            |tag: &String| tag.clone(),
            PresenceMode::PopLayout,
        );
        let tag_rows = rows.rows();
        let change_draft = {
            let draft = draft.clone();
            move |text: String| draft.set(text)
        };
        let add_draft_tag = {
            let draft = draft.clone();
            let tags = tags.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event).to_string() != "Enter" {
                    return;
                }
                if html::is_composing(&event) {
                    return;
                }
                prevent_default();
                let typed = draft.peek().clone();
                let tag = typed.trim().to_string();
                draft.set(String::new());
                if tag.is_empty() {
                    return;
                }
                let is_known = has_tag(&tags.peek(), &tag);
                if is_known {
                    return;
                }
                tags.with_mut(|current| current.push(tag));
            }
        };
        let remove_tag = {
            let input_ref = input_ref.clone();
            move |tag_to_remove: String| {
                tags.with_mut(|current| current.retain(|tag| *tag != tag_to_remove));
                if let Some(element) = input_ref() {
                    spawn(async move {
                        control::focus(&element);
                    });
                }
            }
        };
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Interests"))
            .child(
                Input::new()
                    .placeholder("Add a tag and press Enter")
                    .value(draft())
                    .on_value_change(change_draft)
                    .on_key_down(add_draft_tag)
                    .on_mounted(move |event: FocusHandle| input_ref.set(Some(event))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .mt_1()
                            .flex()
                            .flex_wrap()
                            .gap_1()
                            .empty(|look| look.hidden()),
                    )
                    .role(Role::List)
                    .aria_label("Tags")
                    .children(tag_rows.into_iter().map(|row| {
                        TagRow::new(row.presence, tag_motion)
                            .key(row.key.clone())
                            .tag(row.item.clone())
                            .on_remove(remove_tag)
                    })),
            )
    }
}

struct TagRow {
    key: Key,
    tag: String,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
}

component!(TagRow);

impl TagRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            tag: String::new(),
            presence,
            motion,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = tag.into();
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for TagRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tag,
            presence,
            motion,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let remove_label = format!("Remove {tag}");
        let removed = tag.clone();
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(
                Chip::new()
                    .look(Look::new().h_6().gap_0p5().pr_0p5())
                    .child(tag)
                    .child(
                        html::button()
                            .look(remove_button_look())
                            .on_click(move |_| on_remove.call(removed.clone()))
                            .aria_label(remove_label)
                            .child(XIcon::new()),
                    ),
            )
            .carried(presence)
    }
}
