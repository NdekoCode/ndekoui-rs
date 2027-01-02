use gpui::{FocusHandle, KeyDownEvent};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{AlertCircleIcon, ClockIcon, UserIcon, XIcon};
use ndekoui_gpui::motion::{
    LayoutSlide, PresenceItem, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_layout_slide, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::lib::recipes::control_recipe;
use crate::components::ui::chip::Chip;

const SEPARATOR_KEYS: [&str; 4] = ["Enter", ",", " ", "Tab"];

const CHIP_TRANSITION: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const CHIP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.9),
    ..Target::NONE
};

const CHIP_PRESENCE: PresenceMotion = PresenceMotion {
    initial: CHIP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: CHIP_HIDDEN,
    transition: CHIP_TRANSITION,
    delay: 0.0,
    exit_transition: CHIP_TRANSITION,
    exit_delay: 0.0,
};

const CHIP_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: CHIP_TRANSITION,
    delay: 0.0,
    exit_transition: CHIP_TRANSITION,
    exit_delay: 0.0,
};

fn field_look() -> Look {
    Look::new()
        .flex()
        .min_h_9()
        .cursor_text()
        .flex_wrap()
        .items_center()
        .gap_1()
        .px_1p5()
        .py_1()
}

fn field_focus_look() -> Look {
    Look::new().focus_within(|look| {
        look.border_color(theme().foreground.opacity(0.3))
            .ring(px(3.0), theme().ring.opacity(0.25))
    })
}

fn chip_look() -> Look {
    Look::new()
        .h_6()
        .max_w_56()
        .gap_1()
        .pr_0p5()
        .pl_2()
        .text_size(px(13.0))
}

fn remove_look() -> Look {
    Look::new()
        .flex()
        .size_5()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.1)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn input_look() -> Look {
    Look::new()
        .h_6()
        .min_w_40()
        .flex_1()
        .bg(transparent_black())
        .px_1()
        .text_base()
        .line_height(rems(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipGlyph {
    Clock,
    User,
    AlertCircle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChipLook {
    pub color: &'static str,
    pub icon: Option<ChipGlyph>,
    pub hint: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldChip {
    pub email: String,
    pub look: ChipLook,
}

fn chip_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return CHIP_FADE;
    }
    CHIP_PRESENCE
}

fn glyph_of(glyph: ChipGlyph) -> AnyElement {
    match glyph {
        ChipGlyph::Clock => ClockIcon::new().stroke_width(2.25).into_any_element(),
        ChipGlyph::User => UserIcon::new().stroke_width(2.25).into_any_element(),
        ChipGlyph::AlertCircle => AlertCircleIcon::new().stroke_width(2.25).into_any_element(),
    }
}

fn is_list_separator(character: char) -> bool {
    let is_space = character.is_whitespace();
    let is_punctuation = character == ',' || character == ';';
    is_space || is_punctuation
}

fn layout_of(rows: &[PresenceItem<String, FieldChip>]) -> String {
    let keys: Vec<&str> = rows.iter().map(|row| row.key.as_str()).collect();
    keys.join(",")
}

#[allow(dead_code)]
struct EmailChip {
    key: Key,
    chip: FieldChip,
    presence: PresenceRow,
    motion: PresenceMotion,
    slide: LayoutSlide,
    on_remove: EventHandler<String>,
}

component!(EmailChip);

#[allow(dead_code)]
impl EmailChip {
    #[track_caller]
    pub fn new(
        chip: FieldChip,
        presence: PresenceRow,
        motion: PresenceMotion,
        slide: LayoutSlide,
    ) -> Self {
        Self {
            key: Key::here(),
            chip,
            presence,
            motion,
            slide,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for EmailChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            chip,
            presence,
            motion,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let look = chip.look;
        let has_hint = !look.hint.is_empty();
        let remove_label = format!("Remove {}", chip.email);
        let email = chip.email.clone();
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(
                Chip::new()
                    .look(chip_look())
                    .color(css_color(look.color))
                    .title(look.hint)
                    .children(look.icon.map(glyph_of))
                    .child(div().look(Look::new().truncate()).child(chip.email.clone()))
                    .when(has_hint, |parent| {
                        parent.child(div().look(Look::new().sr_only()).child(look.hint))
                    })
                    .child(
                        html::button()
                            .look(remove_look())
                            .aria_label(remove_label)
                            .on_click(move |_| on_remove.call(email.clone()))
                            .child(XIcon::new().look(Look::new().size_3())),
                    ),
            )
            .carried(presence)
    }
}

#[allow(dead_code)]
pub struct EmailChipsField {
    key: Key,
    id: String,
    chips: Vec<FieldChip>,
    draft: String,
    is_invalid: bool,
    described_by: String,
    on_draft_change: EventHandler<String>,
    on_commit: EventHandler<String>,
    on_remove: EventHandler<String>,
}

component!(EmailChipsField);

#[allow(dead_code)]
impl EmailChipsField {
    #[track_caller]
    pub fn new(chips: Vec<FieldChip>) -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            chips,
            draft: String::new(),
            is_invalid: false,
            described_by: String::new(),
            on_draft_change: Callback::new(|_| {}),
            on_commit: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn draft(mut self, draft: impl Into<String>) -> Self {
        self.draft = draft.into();
        self
    }

    pub fn is_invalid(mut self, is_invalid: bool) -> Self {
        self.is_invalid = is_invalid;
        self
    }

    pub fn described_by(mut self, described_by: impl Into<String>) -> Self {
        self.described_by = described_by.into();
        self
    }

    pub fn on_draft_change(mut self, on_draft_change: impl Fn(String) + 'static) -> Self {
        self.on_draft_change = Callback::new(on_draft_change);
        self
    }

    pub fn on_commit(mut self, on_commit: impl Fn(String) + 'static) -> Self {
        self.on_commit = Callback::new(on_commit);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for EmailChipsField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            chips,
            draft,
            is_invalid,
            on_draft_change,
            on_commit,
            on_remove,
            ..
        } = self;

        let input_ref = use_signal(window, cx, || None::<FocusHandle>);
        let is_pasting = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let motion = chip_variants_of(reduce);
        let slide = use_layout_slide(window, cx);
        let list = use_presence_list(
            window,
            cx,
            &chips,
            |chip: &FieldChip| chip.email.clone(),
            PresenceMode::Sync,
        );
        let rows = list.rows();
        let layout = layout_of(&rows);
        slide.follow(&layout, &CHIP_TRANSITION, reduce);
        let has_draft = !draft.trim().is_empty();
        let last_email = chips.last().map(|chip| chip.email.clone());
        let focus_input = {
            let input_ref = input_ref.clone();
            move || {
                let Some(element) = input_ref() else {
                    return;
                };
                spawn(async move {
                    control::focus(&element);
                });
            }
        };
        let change_draft = {
            let is_pasting = is_pasting.clone();
            let on_commit = on_commit.clone();
            move |event: FormEvent| {
                let value = event.value();
                let was_pasting = *is_pasting.peek();
                is_pasting.set(false);
                let trimmed = value.trim();
                let has_several = trimmed.contains(is_list_separator);
                let commits_paste = was_pasting && has_several;
                if commits_paste {
                    on_commit.call(value);
                    return;
                }
                on_draft_change.call(value);
            }
        };
        let typed = draft.clone();
        let handle_key_down = {
            let has_draft = has_draft.clone();
            let is_pasting = is_pasting.clone();
            let on_commit = on_commit.clone();
            let on_remove = on_remove.clone();
            move |event: KeyDownEvent| {
                is_pasting.set(false);
                let key = html::key_of(&event).to_string();
                let is_separator = SEPARATOR_KEYS.contains(&key.as_str());
                let commits_draft = is_separator && has_draft;
                if commits_draft {
                    prevent_default();
                    on_commit.call(typed.clone());
                    return;
                }
                let is_backspace = key == "Backspace";
                let removes_last = is_backspace && !has_draft;
                let removed = last_email.clone().filter(|_| removes_last);
                if let Some(removed) = removed {
                    on_remove.call(removed);
                }
            }
        };
        let blurred = draft.clone();
        let commit_on_blur = move |_| {
            if has_draft {
                on_commit.call(blurred.clone());
            }
        };
        let invalid_mark = is_invalid.then_some("true");
        let own_field_look = cn([control_recipe(), field_look(), field_focus_look()]);
        html::tag()
            .look(own_field_look)
            .on_click({
                let focus_input = focus_input.clone();
                move |_| focus_input()
            })
            .data("invalid", invalid_mark.is_some())
            .children(rows.into_iter().map(|row| {
                EmailChip::new(row.item, row.presence, motion, slide)
                    .key(row.key.clone())
                    .on_remove({
                        let focus_input = focus_input.clone();
                        let on_remove = on_remove.clone();
                        move |email: String| {
                            on_remove.call(email);
                            focus_input();
                        }
                    })
            }))
            .child(
                html::input()
                    .look(input_look())
                    .on_mounted(move |event| input_ref.set(Some(event)))
                    .id(id)
                    .r#type("email")
                    .data("multiple", true)
                    .value(draft)
                    .aria_invalid(is_invalid)
                    .placeholder("name@company.com")
                    .on_input(change_draft)
                    .on_key_down(handle_key_down)
                    .on_paste(move |_| is_pasting.set(true))
                    .on_blur(commit_on_blur),
            )
    }
}
