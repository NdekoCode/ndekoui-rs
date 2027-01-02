use gpui::{FocusHandle, KeyDownEvent};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{AlertCircleIcon, ClockIcon, UserIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::recipes::control_recipe;
use crate::components::ui::chip::Chip;

use super::invite_emails::{AddressEntry, AddressGlyph, AddressLook, look_of};
use super::motion::chip_variants_of;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldChip {
    pub email: String,
    pub look: AddressLook,
}

const COMMIT_KEYS: [&str; 5] = ["Enter", ",", ";", " ", "Tab"];

const CHIP_SLIDE: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

fn field_look() -> Look {
    Look::new()
        .flex()
        .min_h_9()
        .cursor_text()
        .items_start()
        .gap_1()
        .p_1()
}

fn field_focus_look() -> Look {
    Look::new().focus_within(|look| {
        look.border_color(theme().foreground.opacity(0.3))
            .ring(px(3.0), theme().ring.opacity(0.25))
    })
}

fn scroller_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .max_h(rems(7.0))
        .min_w_0()
        .flex_1()
        .flex_wrap()
        .items_center()
        .gap_1()
        .overflow_y_scroll()
}

fn chip_look() -> Look {
    Look::new()
        .h_6()
        .max_w_full()
        .gap_1()
        .pr_0p5()
        .pl_1p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn remove_look() -> Look {
    Look::new()
        .flex()
        .size_5()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .opacity(0.7)
        .transition(Moves::OPACITY | Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.1)).opacity(1.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).opacity(1.0))
}

fn input_look() -> Look {
    Look::new()
        .h_7()
        .min_w(rems(9.0))
        .flex_1()
        .bg(transparent_black())
        .px_1p5()
        .text_base()
        .line_height(rems(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .disabled(|look| look.cursor_not_allowed())
        .md(|look| look.text_size(px(13.0)))
}

fn chip_of(entry: &AddressEntry) -> FieldChip {
    FieldChip {
        email: entry.email.clone(),
        look: look_of(entry.state),
    }
}

pub fn chips_of(entries: &[AddressEntry]) -> Vec<FieldChip> {
    let chips = entries.iter().map(chip_of);
    chips.collect()
}

fn placeholder_of(has_chips: bool, empty: &'static str, more: &'static str) -> &'static str {
    if has_chips {
        return more;
    }
    empty
}

fn glyph_of(glyph: AddressGlyph) -> AnyElement {
    match glyph {
        AddressGlyph::Clock => ClockIcon::new().stroke_width(2.25).into_any_element(),
        AddressGlyph::User => UserIcon::new().stroke_width(2.25).into_any_element(),
        AddressGlyph::AlertCircle => AlertCircleIcon::new().stroke_width(2.25).into_any_element(),
    }
}

fn layout_of(chips: &[FieldChip]) -> String {
    let emails: Vec<&str> = chips.iter().map(|chip| chip.email.as_str()).collect();
    emails.join(",")
}

struct AddressChip {
    key: Key,
    chip: FieldChip,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
}

component!(AddressChip);

impl AddressChip {
    #[track_caller]
    pub fn new(chip: FieldChip, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            chip,
            presence,
            motion,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for AddressChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            chip,
            presence,
            motion,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let has_hint = !chip.look.hint.is_empty();
        let remove_label = format!("Remove {}", chip.email);
        let email = chip.email.clone();
        html::tag()
            .look(cn([Look::new().flex().max_w_full(), presence.look()]))
            .title(chip.look.hint)
            .child(
                Chip::new()
                    .look(chip_look())
                    .color(css_color(chip.look.color))
                    .children(chip.look.icon.map(glyph_of))
                    .child(div().look(Look::new().truncate()).child(chip.email.clone()))
                    .when(has_hint, |parent| {
                        parent.child(div().look(Look::new().sr_only()).child(chip.look.hint))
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

struct ChipList {
    key: Key,
    chips: Vec<FieldChip>,
    on_remove: EventHandler<String>,
}

roots!(ChipList);

impl ChipList {
    #[track_caller]
    pub fn new(chips: Vec<FieldChip>) -> Self {
        Self {
            key: Key::here(),
            chips,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderRoots for ChipList {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            chips, on_remove, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduces_motion = should_reduce_motion();
        let variants = chip_variants_of(reduces_motion);
        let slide = use_layout_slide(window, cx);
        let layout = layout_of(&chips);
        slide.follow(&layout, &CHIP_SLIDE, reduces_motion);
        let list = use_presence_list(
            window,
            cx,
            &chips,
            |chip: &FieldChip| chip.email.clone(),
            PresenceMode::PopLayout,
        );
        let rows = list.rows();
        Roots::new().children(rows.into_iter().map(|row| {
            AddressChip::new(row.item, row.presence, variants)
                .key(row.key.clone())
                .on_remove({
                    let on_remove = on_remove.clone();
                    move |event| on_remove.call(event)
                })
        }))
    }
}

#[allow(dead_code)]
pub struct AddressField {
    key: Key,
    label: String,
    chips: Vec<FieldChip>,
    on_add: EventHandler<String>,
    on_remove: EventHandler<String>,
    on_submit_shortcut: Option<EventHandler<()>>,
    trailing: Option<AnyElement>,
    placeholder: &'static str,
    more_placeholder: &'static str,
    described_by: Option<String>,
    is_invalid: bool,
    disabled: bool,
    look: Option<Look>,
}

component!(AddressField);

#[allow(dead_code)]
impl AddressField {
    #[track_caller]
    pub fn new(chips: Vec<FieldChip>) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            chips,
            on_add: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
            on_submit_shortcut: None,
            trailing: None,
            placeholder: "name@company.com, another@company.com",
            more_placeholder: "Add another address",
            described_by: None,
            is_invalid: false,
            disabled: false,
            look: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn on_add(mut self, on_add: impl Fn(String) + 'static) -> Self {
        self.on_add = Callback::new(on_add);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }

    pub fn on_submit_shortcut(mut self, on_submit_shortcut: impl Fn(()) + 'static) -> Self {
        self.on_submit_shortcut = Some(Callback::new(on_submit_shortcut));
        self
    }

    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }

    pub fn placeholder(mut self, placeholder: &'static str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn more_placeholder(mut self, more_placeholder: &'static str) -> Self {
        self.more_placeholder = more_placeholder;
        self
    }

    pub fn described_by(mut self, described_by: impl Into<String>) -> Self {
        self.described_by = Some(described_by.into());
        self
    }

    pub fn is_invalid(mut self, is_invalid: bool) -> Self {
        self.is_invalid = is_invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for AddressField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            chips,
            on_add,
            on_remove,
            on_submit_shortcut,
            trailing,
            placeholder,
            more_placeholder,
            is_invalid,
            disabled,
            look,
            ..
        } = self;

        let input_id = use_id(window, cx);
        let input_ref = use_signal(window, cx, || None::<FocusHandle>);
        let draft = use_signal(window, cx, String::new);
        let is_pasting = use_signal(window, cx, || false);
        let has_chips = !chips.is_empty();
        let shown_placeholder = placeholder_of(has_chips, placeholder, more_placeholder);
        let last_email = chips.last().map(|chip| chip.email.clone());
        let typed = draft();
        let focus_input = {
            let input_ref = input_ref.clone();
            move || {
                if let Some(element) = input_ref() {
                    spawn(async move {
                        control::focus(&element);
                    });
                }
            }
        };
        let commit_draft = {
            let draft = draft.clone();
            let on_add = on_add.clone();
            move || {
                let typed = draft.peek().trim().to_string();
                if typed.is_empty() {
                    return false;
                }
                on_add.call(typed);
                draft.set(String::new());
                true
            }
        };
        let change_draft = {
            let draft = draft.clone();
            let is_pasting = is_pasting.clone();
            move |event: FormEvent| {
                let value = event.value();
                if !*is_pasting.peek() {
                    draft.set(value);
                    return;
                }
                is_pasting.set(false);
                on_add.call(value);
                draft.set(String::new());
            }
        };
        let handle_key_down = {
            let commit_draft = commit_draft.clone();
            let is_pasting = is_pasting.clone();
            let on_remove = on_remove.clone();
            move |event: KeyDownEvent| {
                is_pasting.set(false);
                let key = html::key_of(&event).to_string();
                let is_enter = key == "Enter";
                let modifiers = event.keystroke.modifiers;
                let has_modifier = modifiers.platform || modifiers.control;
                let is_draft_empty = draft.peek().trim().is_empty();
                let is_submit_shortcut = is_enter && has_modifier;
                let is_enter_on_empty_line = is_enter && is_draft_empty;
                let asks_to_send = is_submit_shortcut || is_enter_on_empty_line;
                let shortcut = on_submit_shortcut.clone().filter(|_| asks_to_send);
                if let Some(shortcut) = shortcut {
                    prevent_default();
                    commit_draft();
                    shortcut.call(());
                    return;
                }
                let is_commit_key = COMMIT_KEYS.contains(&key.as_str());
                if is_commit_key {
                    let has_committed = commit_draft();
                    let is_tab = key == "Tab";
                    let keeps_tab_moving = is_tab && !has_committed;
                    if !keeps_tab_moving {
                        prevent_default();
                    }
                    return;
                }
                let is_backspace = key == "Backspace";
                let is_draft_blank = draft.peek().is_empty();
                let takes_last_chip = is_backspace && is_draft_blank;
                let taken = last_email.clone().filter(|_| takes_last_chip);
                if let Some(taken) = taken {
                    on_remove.call(taken);
                }
            }
        };
        let caller_looks = look.unwrap_or_default();
        let own_field_look = cn([
            control_recipe(),
            field_look(),
            field_focus_look(),
            caller_looks,
        ]);
        let invalid_mark = is_invalid.then_some("true");
        let trailing_view = trailing.map(|trailing| {
            div()
                .look(Look::new().flex().h_7().flex_shrink_0().items_center())
                .child(trailing)
                .into_any_element()
        });
        html::tag()
            .look(own_field_look)
            .on_click({
                let focus_input = focus_input.clone();
                move |_| focus_input()
            })
            .data("invalid", invalid_mark.is_some())
            .child(
                div()
                    .look(scroller_look())
                    .when(has_chips, |parent| {
                        let list = ChipList::new(chips.clone()).on_remove(move |email: String| {
                            on_remove.call(email);
                            focus_input();
                        });
                        parent.children(list.roots(window, cx))
                    })
                    .child(
                        html::label()
                            .look(Look::new().sr_only())
                            .r#for(input_id.clone())
                            .child(label),
                    )
                    .child(
                        html::input()
                            .look(input_look())
                            .on_mounted(move |event| input_ref.set(Some(event)))
                            .id(input_id)
                            .r#type("text")
                            .value(typed)
                            .disabled(disabled)
                            .aria_invalid(invalid_mark.is_some())
                            .placeholder(shown_placeholder)
                            .on_input(change_draft)
                            .on_key_down(handle_key_down)
                            .on_paste(move |_| is_pasting.set(true))
                            .on_blur(move |_| {
                                commit_draft();
                            }),
                    ),
            )
            .children(trailing_view)
    }
}
