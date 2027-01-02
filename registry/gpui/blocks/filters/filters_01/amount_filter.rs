use gpui::Role;
use ndekoui_gpui::css::css_length;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::slider::{
    Slider as SliderPrimitive, SliderControl, SliderIndicator, SliderThumb, SliderTrack,
};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{
    Align, Popover, PopoverClose, PopoverContent, PopoverTitle, PopoverTrigger,
};

use super::data::{AMOUNT_BOUNDS, AMOUNT_PRESETS, AmountRange, Invoice};
use super::invoice_model::{
    CURRENCY_FORMAT, CURRENCY_LOCALE, FULL_RANGE, HistogramBin, format_amount, histogram_of,
    invoice_count_label, invoices_in_range, is_full_range, range_label_of, total_of,
};

const THUMB_LABELS: [&str; 2] = ["Lowest amount", "Highest amount"];

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SWAP_SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn thumb_look() -> Look {
    Look::new()
        .group("thumb")
        .relative()
        .block()
        .size_4()
        .flex_shrink_0()
        .rounded_full()
        .bg(white())
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.18)).blur_radius(px(3.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.15))
        .transition(Moves::MOVE | Moves::SHADOW, 150, Curve::OutStrong)
        .group_data("range", "gliding", |look| {
            look.transition_moves(Moves::SIZE | Moves::MOVE | Moves::SHADOW)
                .transition_duration(200)
        })
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
        .when_data("dragging", |look| look.scale(1.1))
}

fn indicator_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .rounded_full()
        .group_data("range", "gliding", |look| {
            look.transition(Moves::SIZE, 200, Curve::OutStrong)
        })
}

fn preset_look() -> Look {
    Look::new()
        .when_data("aria-pressed", |look| {
            look.bg(theme().primary.opacity(0.1))
                .text_color(theme().primary_ink)
                .ring_color(theme().primary.opacity(0.3))
        })
        .dark(|look| {
            look.when_data("aria-pressed", |look| {
                look.bg(theme().primary.opacity(0.15))
            })
        })
}

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn range_of(values: &[f64]) -> AmountRange {
    let start = values.first().copied();
    let start = start.unwrap_or(AMOUNT_BOUNDS.min);
    let end = values.get(1).copied();
    let end = end.unwrap_or(AMOUNT_BOUNDS.max);
    (start, end)
}

fn bar_height_of(bin: HistogramBin) -> String {
    if bin.count == 0 {
        return "2px".to_string();
    }
    let share = bin.share * 100.0;
    let percent = share.max(8.0);
    format!("{percent}%")
}

fn bar_style_of(bin: HistogramBin) -> Look {
    let height = bar_height_of(bin);
    Look::new().h(css_length(&height))
}

fn bar_tone_of(bin: HistogramBin) -> Look {
    if bin.is_in_range {
        return Look::new().bg(theme().primary);
    }
    Look::new().bg(theme().foreground.opacity(0.1))
}

fn bar_look_of(bin: HistogramBin) -> Look {
    let tone = bar_tone_of(bin);
    cn([
        Look::new()
            .flex_1()
            .rounded(px(3.0))
            .transition(Moves::COLORS, 150, Curve::Default),
        tone,
    ])
}

fn trigger_label_of(range: AmountRange) -> String {
    if is_full_range(range) {
        return "Any amount".to_string();
    }
    range_label_of(range)
}

fn gliding_attribute_of(is_gliding: bool) -> Option<&'static str> {
    if is_gliding {
        return Some("true");
    }
    None
}

fn pressed_text_of(range: AmountRange, draft: AmountRange) -> String {
    let is_current = range == draft;
    is_current.to_string()
}

struct Histogram {
    key: Key,
    bins: Vec<HistogramBin>,
}

component!(Histogram);

impl Histogram {
    #[track_caller]
    pub fn new(bins: Vec<HistogramBin>) -> Self {
        Self {
            key: Key::here(),
            bins,
        }
    }
}

impl RenderOnce for Histogram {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { bins, .. } = self;

        div()
            .look(Look::new().flex().h_16().items_end().gap_0p5())
            .data("aria-hidden", true)
            .children(bins.into_iter().enumerate().map(|(index, bin)| {
                div()
                    .id(index)
                    .look(cn([bar_style_of(bin), bar_look_of(bin)]))
            }))
    }
}

struct RangeSlider {
    key: Key,
    value: AmountRange,
    is_gliding: bool,
    on_value_change: EventHandler<AmountRange>,
    on_value_committed: EventHandler<AmountRange>,
}

component!(RangeSlider);

impl RangeSlider {
    #[track_caller]
    pub fn new(value: AmountRange) -> Self {
        Self {
            key: Key::here(),
            value,
            is_gliding: false,
            on_value_change: Callback::new(|_| {}),
            on_value_committed: Callback::new(|_| {}),
        }
    }

    pub fn is_gliding(mut self, is_gliding: bool) -> Self {
        self.is_gliding = is_gliding;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(AmountRange) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn on_value_committed(
        mut self,
        on_value_committed: impl Fn(AmountRange) + 'static,
    ) -> Self {
        self.on_value_committed = Callback::new(on_value_committed);
        self
    }
}

impl RenderOnce for RangeSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            is_gliding,
            on_value_change,
            on_value_committed,
            ..
        } = self;

        let minimum_steps = AMOUNT_BOUNDS.min_gap / AMOUNT_BOUNDS.step;
        let (start, end) = value;
        let gliding = gliding_attribute_of(is_gliding);
        let amount_aria_text = use_callback(window, cx, |(_, value, _): (String, f64, usize)| {
            format_amount(value)
        });
        let change_range = move |next: Vec<f64>| {
            let range = range_of(&next);
            on_value_change.call(range);
        };
        let commit_range = move |next: Vec<f64>| {
            let range = range_of(&next);
            on_value_committed.call(range);
        };
        SliderPrimitive::new()
            .look(Look::new().group("range").w_full())
            .value(vec![start, end])
            .min(AMOUNT_BOUNDS.min)
            .max(AMOUNT_BOUNDS.max)
            .step(AMOUNT_BOUNDS.step)
            .min_steps_between_values(minimum_steps)
            .on_value_change(change_range)
            .on_value_committed(commit_range)
            .data("gliding", gliding.is_some())
            .child(
                SliderControl::new()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .w_full()
                            .items_center()
                            .py_2()
                            .select_none(),
                    )
                    .child(
                        SliderTrack::new()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.1))
                                    .relative()
                                    .h_1()
                                    .w_full()
                                    .flex_grow_1()
                                    .rounded_full(),
                            )
                            .child(SliderIndicator::new().look(indicator_look()))
                            .children(THUMB_LABELS.iter().enumerate().map(|(index, label)| {
                                SliderThumb::new()
                                    .key(*label)
                                    .look(thumb_look())
                                    .index(index)
                                    .aria_label(label.to_string())
                                    .value_text(Callback::new({
                                        let amount_aria_text = amount_aria_text.clone();
                                        move |event| amount_aria_text.call(event)
                                    }))
                            })),
                    ),
            )
    }
}

struct PresetList {
    key: Key,
    draft: AmountRange,
    on_pick: EventHandler<AmountRange>,
}

component!(PresetList);

impl PresetList {
    #[track_caller]
    pub fn new(draft: AmountRange) -> Self {
        Self {
            key: Key::here(),
            draft,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(AmountRange) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for PresetList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { draft, on_pick, .. } = self;

        div()
            .look(Look::new().flex().flex_wrap().gap_1p5())
            .role(Role::Group)
            .aria_label("Common ranges")
            .children(AMOUNT_PRESETS.iter().map(|preset| {
                Button::new()
                    .key(preset.label)
                    .look(preset_look())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .aria_pressed(pressed_text_of(preset.range, draft) == "true")
                    .on_click({
                        let on_pick = on_pick.clone();
                        let preset = preset.clone();
                        move |_| on_pick.call(preset.range)
                    })
                    .child(preset.label)
            }))
    }
}

struct AmountPanel {
    key: Key,
    invoices: Vec<&'static Invoice>,
    value: AmountRange,
    on_value_change: EventHandler<AmountRange>,
}

component!(AmountPanel);

impl AmountPanel {
    #[track_caller]
    pub fn new(invoices: Vec<&'static Invoice>, value: AmountRange) -> Self {
        Self {
            key: Key::here(),
            invoices,
            value,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(AmountRange) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for AmountPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            invoices,
            value,
            on_value_change,
            ..
        } = self;

        let draft = use_signal(window, cx, || value);
        let is_gliding = use_signal(window, cx, || false);
        let current = draft();
        let bins = histogram_of(&invoices, current);
        let matches = invoices_in_range(&invoices, current);
        let match_count = matches.len();
        let match_value = match_count as f64;
        let match_total = total_of(&matches);
        let count_noun = invoice_count_label(match_count);
        let is_reset = is_full_range(current);
        let draft_label = range_label_of(current);
        let follow_pointer = {
            let draft = draft.clone();
            let is_gliding = is_gliding.clone();
            move |range: AmountRange| {
                is_gliding.set(false);
                draft.set(range);
            }
        };
        let jump_to = use_callback(window, cx, {
            let is_gliding = is_gliding.clone();
            let on_value_change = on_value_change.clone();
            move |range: AmountRange| {
                is_gliding.set(true);
                draft.set(range);
                on_value_change.call(range);
            }
        });
        let lowest = format_amount(AMOUNT_BOUNDS.min);
        let highest = format_amount(AMOUNT_BOUNDS.max);
        let done_look = button_variants(ButtonVariant::Default, ButtonSize::Sm);
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(PopoverTitle::new().child("Amount"))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(draft_label),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(Histogram::new(bins))
                    .child(
                        RangeSlider::new(current)
                            .is_gliding(is_gliding())
                            .on_value_change(follow_pointer)
                            .on_value_committed(move |event| on_value_change.call(event)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .justify_between()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(div().child(lowest))
                            .child(div().child(highest)),
                    ),
            )
            .child(PresetList::new(current).on_pick({
                let jump_to = jump_to.clone();
                move |range: AmountRange| jump_to.call(range)
            }))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2().pt_1())
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .value(match_value),
                            )
                            .child(format!(" {count_noun} · "))
                            .child(
                                MotionNumber::new()
                                    .value(match_total)
                                    .locale(CURRENCY_LOCALE)
                                    .format(CURRENCY_FORMAT),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .disabled(is_reset)
                            .on_click(move |_| jump_to.call(FULL_RANGE))
                            .child("Reset"),
                    )
                    .child(PopoverClose::new().look(done_look).child("Done")),
            )
    }
}

struct LabelRow {
    key: Key,
    label: String,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LabelRow);

impl LabelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            presence,
            motion,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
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
        div()
            .look(cn([Look::new().tabular(), presence.look()]))
            .child(label)
            .carried(presence)
    }
}

pub struct AmountFilter {
    key: Key,
    invoices: Vec<&'static Invoice>,
    value: AmountRange,
    on_value_change: EventHandler<AmountRange>,
}

component!(AmountFilter);

#[allow(dead_code)]
impl AmountFilter {
    #[track_caller]
    pub fn new(invoices: Vec<&'static Invoice>, value: AmountRange) -> Self {
        Self {
            key: Key::here(),
            invoices,
            value,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(AmountRange) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for AmountFilter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            invoices,
            value,
            on_value_change,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = swap_variants_of(should_reduce_motion());
        let label = trigger_label_of(value);
        let is_filtered = !is_full_range(value);
        let labels = use_swap(window, cx, &label, String::clone);
        let label_rows = labels.rows();
        let clear = use_presence(window, cx, is_filtered, variants);
        let outline = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let trigger_look = cn([outline, Look::new().gap_1p5().pr_2p5()]);
        div()
            .look(Look::new().flex().items_center().gap_1())
            .child(
                Popover::new()
                    .child(
                        PopoverTrigger::new()
                            .look(trigger_look)
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Amount"),
                            )
                            .child(
                                AnimatedSize::new()
                                    .r#as(AnimatedSizeAs::Span)
                                    .axis(SizeAxis::Width)
                                    .content_look(Look::new().relative().flex())
                                    .children(label_rows.into_iter().map(|row| {
                                        LabelRow::new(row.presence, variants)
                                            .key(row.key.to_string())
                                            .label(row.item.to_string())
                                    })),
                            )
                            .child(
                                ChevronDownIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_3p5(),
                                ),
                            ),
                    )
                    .child(
                        PopoverContent::new()
                            .look(Look::new().w_80())
                            .align(Align::Start)
                            .child(AmountPanel::new(invoices, value).on_value_change({
                                let on_value_change = on_value_change.clone();
                                move |event| on_value_change.call(event)
                            })),
                    ),
            )
            .when(clear.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().flex(), clear.look()]))
                        .child(
                            Button::new()
                                .look(Look::new().rounded_full())
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .aria_label("Clear the amount filter")
                                .on_click(move |_| on_value_change.call(FULL_RANGE))
                                .child(XIcon::new()),
                        )
                        .carried(clear),
                )
            })
    }
}
