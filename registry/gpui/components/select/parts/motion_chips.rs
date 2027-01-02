use ndekoui_gpui::motion::{
    CubicBezier, LayoutSlide, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_layout_slide, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::combobox::{ComboboxChip, ComboboxChipRemove, ItemLabel};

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

fn chosen_of(items: &[ItemLabel], values: &[String]) -> Vec<ItemLabel> {
    let mut chosen = Vec::with_capacity(values.len());
    for value in values {
        let found = items.iter().find(|item| item.value == *value);
        let Some(item) = found else {
            continue;
        };
        chosen.push(item.clone());
    }
    chosen
}

pub struct MotionChips {
    key: Key,
    items: Vec<ItemLabel>,
    values: Vec<String>,
    input: Option<AnyElement>,
}

component!(MotionChips);

#[allow(dead_code)]
impl MotionChips {
    #[track_caller]
    pub fn new(items: Vec<ItemLabel>, values: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            items,
            values,
            input: None,
        }
    }

    /// The field that goes on after the chips, on the same line while there is room.
    pub fn input(mut self, input: impl IntoElement) -> Self {
        self.input = Some(input.into_any_element());
        self
    }
}

impl RenderOnce for MotionChips {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            items,
            values,
            input,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let chip_motion = chip_variants_of(reduce);
        let chosen = chosen_of(&items, &values);
        let layout = values.join("\n");
        let slide = use_layout_slide(window, cx);
        slide.follow(&layout, &CHIP_TRANSITION, reduce);
        let rows = use_presence_list(
            window,
            cx,
            &chosen,
            |item: &ItemLabel| item.value.clone(),
            PresenceMode::PopLayout,
        );
        let chip_rows = rows.rows();
        let row = Look::new()
            .flex()
            .w_full()
            .flex_wrap()
            .items_center()
            .gap_1();
        div()
            .look(row)
            .children(chip_rows.into_iter().map(|row| {
                MotionChip::new(row.item, row.presence, chip_motion, slide).key(row.key.clone())
            }))
            .children(input)
            .into_any_element()
    }
}

#[allow(dead_code)]
struct MotionChip {
    key: Key,
    item: ItemLabel,
    presence: PresenceRow,
    motion: PresenceMotion,
    slide: LayoutSlide,
}

component!(MotionChip);

#[allow(dead_code)]
impl MotionChip {
    #[track_caller]
    pub fn new(
        item: ItemLabel,
        presence: PresenceRow,
        motion: PresenceMotion,
        slide: LayoutSlide,
    ) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            motion,
            slide,
        }
    }
}

impl RenderOnce for MotionChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let label = item.label;
        let remove_label = format!("Remove {label}");
        ComboboxChip::new()
            .look(presence.look())
            .aria_label(label.clone())
            .child(label)
            .child(ComboboxChipRemove::new().aria_label(remove_label))
            .carried(presence)
    }
}
