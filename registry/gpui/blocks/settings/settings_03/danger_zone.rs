use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::WORKSPACE_FACTS;
use super::settings_kit::SettingsRow;

const HOLD_MS: u64 = 2000;

const HOLD_KEYS: [&str; 2] = [" ", "Enter"];

fn hold_button_look() -> Look {
    Look::new()
        .text_color(theme().destructive_ink)
        .overflow_hidden()
        .select_none()
}

fn fill_look() -> Look {
    Look::new()
        .bg(theme().destructive.opacity(0.15))
        .absolute()
        .inset_0()
}

fn fade_fill_look() -> Look {
    Look::new()
        .opacity(0.0)
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn fade_fill_holding_look() -> Look {
    Look::new()
        .opacity(1.0)
        .transition_duration(2000)
        .transition_curve(Curve::Linear)
}

fn clip_fill_look() -> Look {
    Look::new()
        .clip(0.0, 1.0, 0.0, 0.0)
        .transition(Moves::OPACITY, 200, Curve::OutStrong)
}

fn clip_fill_holding_look() -> Look {
    Look::new()
        .clip(0.0, 0.0, 0.0, 0.0)
        .transition_duration(2000)
        .transition_curve(Curve::Linear)
}

fn consequences_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .children_look(|look| {
            look.not_last(|look| look.border_b(theme().hairline).border_color(theme().border))
        })
        .flex()
        .flex_col()
        .rounded(theme().radius_lg)
        .text_size(px(13.0))
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const LINE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-4.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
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
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn line_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LINE_VARIANTS
}

fn is_hold_key(event: &KeyDownEvent) -> bool {
    let key = html::key_of(&event).to_string();
    HOLD_KEYS.contains(&key.as_str())
}

fn fill_parts_of(should_reduce_motion: bool) -> [Look; 2] {
    if should_reduce_motion {
        return [fade_fill_look(), fade_fill_holding_look()];
    }
    [clip_fill_look(), clip_fill_holding_look()]
}

fn holding_part_of(is_holding: bool, holding: Look) -> Look {
    if is_holding {
        return holding;
    }
    Look::new()
}

fn hold_fill_look_of(is_holding: bool, should_reduce_motion: bool) -> Look {
    let [resting, holding] = fill_parts_of(should_reduce_motion);
    let shown_holding = holding_part_of(is_holding, holding);
    let fill = cn([resting, shown_holding]);
    cn([fill_look(), fill])
}

fn hold_label_of(is_holding: bool, label: &'static str) -> &'static str {
    if is_holding {
        return "Keep holding";
    }
    label
}

fn label_key_of(label: &&'static str) -> &'static str {
    label
}

fn slot_key_of(slot_key: &bool) -> bool {
    *slot_key
}

fn start_hold(is_holding: Signal<bool>) {
    let is_held = *is_holding.peek();
    if is_held {
        return;
    }
    is_holding.set(true);
}

fn stop_hold(is_holding: Signal<bool>) {
    is_holding.set(false);
}

struct LabelRow {
    key: Key,
    label: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LabelRow);

impl LabelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            label: "",
            presence,
            motion,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for LabelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div().look(presence.look()).child(label).carried(presence)
    }
}

struct HoldButton {
    key: Key,
    label: &'static str,
    hint: &'static str,
    on_complete: EventHandler<()>,
}

roots!(HoldButton);

impl HoldButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            hint: "",
            on_complete: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn hint(mut self, hint: &'static str) -> Self {
        self.hint = hint;
        self
    }

    pub fn on_complete(mut self, on_complete: impl Fn(()) + 'static) -> Self {
        self.on_complete = Callback::new(on_complete);
        self
    }
}

impl RenderRoots for HoldButton {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            label,
            hint,
            on_complete,
            ..
        } = self;

        let is_holding = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = swap_variants_of(should_reduce_motion());
        let own_fill_look = hold_fill_look_of(is_holding(), should_reduce_motion());
        let shown_label = hold_label_of(is_holding(), label);
        let labels = use_swap(window, cx, &shown_label, label_key_of);
        let rows = labels.rows();
        use_cleanup_effect(window, cx, {
            let is_holding = is_holding.clone();
            move || {
                if !is_holding() {
                    return;
                }
                let complete = {
                    let is_holding = is_holding.clone();
                    let on_complete = on_complete.clone();
                    move || {
                        is_holding.set(false);
                        on_complete.call(());
                    }
                };
                let timer = start_timeout(complete, HOLD_MS);
                on_cleanup(move || timer.clear());
            }
        });
        let press_key = {
            let is_holding = is_holding.clone();
            move |event: KeyDownEvent| {
                if !is_hold_key(&event) {
                    return;
                }
                prevent_default();
                if !event.is_held {
                    start_hold(is_holding);
                }
            }
        };
        let release_key = {
            let is_holding = is_holding.clone();
            move |event: KeyDownEvent| {
                if is_hold_key(&event) {
                    stop_hold(is_holding);
                }
            }
        };
        Roots::new()
            .child(
                Button::new()
                    .look(hold_button_look())
                    .variant(ButtonVariant::Outline)
                    .on_pointer_down({
                        let is_holding = is_holding.clone();
                        move |_| start_hold(is_holding)
                    })
                    .on_pointer_up({
                        let is_holding = is_holding.clone();
                        move |_| stop_hold(is_holding)
                    })
                    .on_pointer_leave({
                        let is_holding = is_holding.clone();
                        move |_| stop_hold(is_holding)
                    })
                    .on_pointer_cancel({
                        let is_holding = is_holding.clone();
                        move |_| stop_hold(is_holding)
                    })
                    .on_key_down(press_key)
                    .on_key_up(release_key)
                    .on_blur(move |_| stop_hold(is_holding))
                    .child(div().look(own_fill_look).data("aria-hidden", true))
                    .child(
                        AnimatedSize::new()
                            .r#as(AnimatedSizeAs::Span)
                            .axis(SizeAxis::Width)
                            .content_look(Look::new().relative().flex())
                            .children(rows.into_iter().map(|row| {
                                LabelRow::new(row.presence, motion)
                                    .key(row.key)
                                    .label(row.item)
                            })),
                    ),
            )
            .child(div().look(Look::new().sr_only()).child(hint))
    }
}

struct LineRow {
    key: Key,
    text: String,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LineRow);

impl LineRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            presence,
            motion,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for LineRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().block(), presence.look()]))
            .child(text)
            .carried(presence)
    }
}

struct SwappingLine {
    key: Key,
    text: String,
}

component!(SwappingLine);

impl SwappingLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for SwappingLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = line_variants_of(should_reduce_motion());
        let lines = use_swap(window, cx, &text, String::clone);
        let rows = lines.rows();
        div()
            .look(Look::new().relative().block())
            .children(rows.into_iter().map(|row| {
                LineRow::new(row.presence, motion)
                    .key(row.key.to_string())
                    .text(row.item.to_string())
            }))
    }
}

struct SlotRow {
    key: Key,
    slot_key: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
    content: Callback<bool, AnyElement>,
}

component!(SlotRow);

impl SlotRow {
    #[track_caller]
    pub fn new(
        presence: PresenceRow,
        motion: PresenceMotion,
        content: impl Fn(bool) -> AnyElement + 'static,
    ) -> Self {
        Self {
            key: Key::here(),
            slot_key: false,
            presence,
            motion,
            content: Callback::new(content),
        }
    }

    pub fn slot_key(mut self, slot_key: bool) -> Self {
        self.slot_key = slot_key;
        self
    }
}

impl RenderOnce for SlotRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            slot_key,
            presence,
            motion,
            content,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let control = content.call(slot_key);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(control)
            .carried(presence)
    }
}

struct SwapSlot {
    key: Key,
    slot_key: bool,
    content: Callback<bool, AnyElement>,
}

component!(SwapSlot);

impl SwapSlot {
    #[track_caller]
    pub fn new(content: impl Fn(bool) -> AnyElement + 'static) -> Self {
        Self {
            key: Key::here(),
            slot_key: false,
            content: Callback::new(content),
        }
    }

    pub fn slot_key(mut self, slot_key: bool) -> Self {
        self.slot_key = slot_key;
        self
    }
}

impl RenderOnce for SwapSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            slot_key, content, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = swap_variants_of(should_reduce_motion());
        let slots = use_swap(window, cx, &slot_key, slot_key_of);
        let rows = slots.rows();
        AnimatedSize::new()
            .axis(SizeAxis::Width)
            .content_look(Look::new().relative().flex().justify_end())
            .children(rows.into_iter().map(|row| {
                SlotRow::new(row.presence, motion, {
                    let content = content.clone();
                    move |event| content.call(event)
                })
                .key(row.key.to_string())
                .slot_key(row.item)
            }))
    }
}

fn grouped_of(value: u32) -> String {
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(f64::from(value))
}

fn count_of(count: u32, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("1 {singular}");
    }
    let digits = grouped_of(count);
    format!("{digits} {plural}")
}

fn members_label() -> String {
    count_of(WORKSPACE_FACTS.members, "member", "members")
}

fn projects_label() -> String {
    count_of(WORKSPACE_FACTS.projects, "project", "projects")
}

fn tasks_label() -> String {
    count_of(WORKSPACE_FACTS.tasks, "task", "tasks")
}

fn grace_label() -> String {
    count_of(WORKSPACE_FACTS.grace_days, "day", "days")
}

fn access_line_of(members: u32) -> String {
    if members == 1 {
        return "1 member loses access".to_string();
    }
    format!("{} lose access", members_label())
}

fn archive_line_of(is_archived: bool) -> &'static str {
    if is_archived {
        return "Archived just now. Everyone can read, nobody can edit or track time";
    }
    "Everyone keeps read access; nobody can edit or track time until you restore it"
}

fn delete_line_of(is_scheduled: bool) -> String {
    if is_scheduled {
        return format!(
            "Deletion scheduled for {}. Until then you can cancel it",
            WORKSPACE_FACTS.deletion_date
        );
    }
    format!(
        "After {}, removes {}, {} and {}",
        grace_label(),
        members_label(),
        projects_label(),
        tasks_label()
    )
}

fn archive_control_of(is_archived: bool, archived: Signal<bool>) -> AnyElement {
    if is_archived {
        return Button::new()
            .variant(ButtonVariant::Outline)
            .on_click(move |_| archived.set(false))
            .child("Restore workspace")
            .into_any_element();
    }
    HoldButton::new()
        .label("Hold to archive")
        .hint("Press and hold for two seconds to archive the workspace")
        .on_complete(move |()| archived.set(true))
        .into_any_element()
}

fn delete_control_of(
    is_scheduled: bool,
    scheduled: Signal<bool>,
    is_dialog_open: Signal<bool>,
    typed_name: Signal<String>,
) -> AnyElement {
    if is_scheduled {
        return Button::new()
            .variant(ButtonVariant::Outline)
            .on_click(move |_| scheduled.set(false))
            .child("Cancel deletion")
            .into_any_element();
    }
    let open_deletion = move |_: ClickEvent| {
        typed_name.set(String::new());
        is_dialog_open.set(true);
    };
    Button::new()
        .look(Look::new().text_color(theme().destructive_ink))
        .variant(ButtonVariant::Outline)
        .on_click(open_deletion)
        .child("Delete workspace")
        .into_any_element()
}

fn is_name_typed_of(typed: &str, name: &str) -> bool {
    typed.trim() == name
}

pub struct DangerZone {
    key: Key,
    workspace_name: String,
}

roots!(DangerZone);
ndekoui_gpui::default_new!(DangerZone);

#[allow(dead_code)]
impl DangerZone {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            workspace_name: String::new(),
        }
    }

    pub fn workspace_name(mut self, workspace_name: impl Into<String>) -> Self {
        self.workspace_name = workspace_name.into();
        self
    }
}

impl RenderRoots for DangerZone {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { workspace_name, .. } = self;

        let is_archived = use_signal(window, cx, || false);
        let is_deletion_scheduled = use_signal(window, cx, || false);
        let is_dialog_open = use_signal(window, cx, || false);
        let typed_name = use_signal(window, cx, String::new);
        let confirm_field_id = use_id(window, cx);
        let label_for = confirm_field_id.clone();
        let is_name_typed = is_name_typed_of(&typed_name.read(), &workspace_name);
        let is_name_missing = !is_name_typed;
        let archive_line = archive_line_of(is_archived());
        let delete_line = delete_line_of(is_deletion_scheduled());
        let grace_note = format!(
            "Nothing is removed for {}. After that it cannot be undone.",
            grace_label()
        );
        let access_line = access_line_of(WORKSPACE_FACTS.members);
        let loss_line = format!("{} and {} are deleted", projects_label(), tasks_label());
        let archive_content = {
            let is_archived = is_archived.clone();
            move |is_archived_now: bool| archive_control_of(is_archived_now, is_archived)
        };
        let delete_content = {
            let is_deletion_scheduled = is_deletion_scheduled.clone();
            let is_dialog_open = is_dialog_open.clone();
            let typed_name = typed_name.clone();
            move |is_scheduled: bool| {
                delete_control_of(
                    is_scheduled,
                    is_deletion_scheduled,
                    is_dialog_open,
                    typed_name,
                )
            }
        };
        Roots::new()
            .child(
                SettingsRow::new()
                    .label("Archive workspace")
                    .line(SwappingLine::new().text(archive_line).into_any_element())
                    .child(SwapSlot::new(archive_content).slot_key(is_archived())),
            )
            .child(
                SettingsRow::new()
                    .label("Delete workspace")
                    .line(SwappingLine::new().text(delete_line).into_any_element())
                    .child(SwapSlot::new(delete_content).slot_key(is_deletion_scheduled())),
            )
            .child(
                AlertDialog::new()
                    .open(is_dialog_open())
                    .on_open_change(move |is_open: bool| is_dialog_open.set(is_open))
                    .child(
                        AlertDialogContent::new()
                            .child(
                                AlertDialogHeader::new()
                                    .child(
                                        AlertDialogTitle::new()
                                            .child(format!("Delete {workspace_name}?")),
                                    )
                                    .child(AlertDialogDescription::new().child(grace_note)),
                            )
                            .child(
                                div()
                                    .look(consequences_look())
                                    .role(Role::List)
                                    .child(div().look(Look::new().px_3().py_2()).child(access_line))
                                    .child(div().look(Look::new().px_3().py_2()).child(loss_line))
                                    .child(
                                        div()
                                            .look(Look::new().px_3().py_2())
                                            .child("Timesheets stay downloadable until the end"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1p5())
                                    .child(
                                        html::label()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .r#for(label_for)
                                            .child("Type ")
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().foreground)
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(workspace_name),
                                            )
                                            .child(" to confirm"),
                                    )
                                    .child(
                                        Input::new()
                                            .id(confirm_field_id)
                                            .value(typed_name())
                                            .on_value_change(move |name: String| {
                                                typed_name.set(name)
                                            }),
                                    ),
                            )
                            .child(
                                AlertDialogFooter::new()
                                    .child(AlertDialogCancel::new().child("Keep workspace"))
                                    .child(
                                        AlertDialogAction::new()
                                            .variant(ButtonVariant::Destructive)
                                            .disabled(is_name_missing)
                                            .on_click(move |_| is_deletion_scheduled.set(true))
                                            .child("Delete workspace"),
                                    ),
                            ),
                    ),
            )
    }
}
