use ndekoui_gpui::icons::{ArrowRightIcon, FolderIcon, LayoutGridIcon, LifeBuoyIcon, UsersIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, TravelGroup, use_row_presence,
    use_swap, use_travel, use_travel_group,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};

struct OnboardingStep {
    title: &'static str,
    description: &'static str,
    icon: fn() -> AnyElement,
    style: fn() -> Look,
}

const STEPS: [OnboardingStep; 4] = [
    OnboardingStep {
        title: "Welcome to your workspace",
        description: "Projects, tasks and docs live side by side here. This tour takes less than a minute.",
        icon: layout_grid_glyph,
        style: || Look::new().var("gem", theme().primary),
    },
    OnboardingStep {
        title: "Plan with projects",
        description: "Group tasks into projects, give them a due date and see what is late before anyone asks.",
        icon: folder_glyph,
        style: || Look::new().var("gem", theme().info),
    },
    OnboardingStep {
        title: "Invite your team",
        description: "Teammates join with a link and only see the projects you share with them.",
        icon: users_glyph,
        style: || Look::new().var("gem", theme().success),
    },
    OnboardingStep {
        title: "Get help at any time",
        description: "Press the question mark key anywhere to see the shortcuts, or write to support from the help menu.",
        icon: life_buoy_glyph,
        style: || Look::new().var("gem", theme().warning),
    },
];

const STEP_COUNT: usize = STEPS.len();

const LAST_STEP_INDEX: usize = STEP_COUNT - 1;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const TRAVEL_TRANSITION: Transition =
    Transition::tween(0.25, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

const GLYPH_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const GLYPH_VARIANTS: PresenceMotion = PresenceMotion {
    initial: GLYPH_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: GLYPH_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const TEXT_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const TEXT_VARIANTS: PresenceMotion = PresenceMotion {
    initial: TEXT_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: TEXT_HIDDEN,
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

fn glyph_plate_look() -> Look {
    Look::new()
        .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
        .flex()
        .size(rems(3.5))
        .items_center()
        .justify_center()
        .rounded(theme().radius_2xl)
}

fn next_arrow_look() -> Look {
    Look::new()
        .mr_neg_1()
        .opacity(0.6)
        .transition(Moves::MOVE, 150, Curve::Default)
        .group_hover("group", |look| look.translate_x(rems(0.125)))
}

fn layout_grid_glyph() -> AnyElement {
    LayoutGridIcon::new()
        .look(Look::new().size_7())
        .into_any_element()
}

fn folder_glyph() -> AnyElement {
    FolderIcon::new()
        .look(Look::new().size_7())
        .into_any_element()
}

fn users_glyph() -> AnyElement {
    UsersIcon::new()
        .look(Look::new().size_7())
        .into_any_element()
}

fn life_buoy_glyph() -> AnyElement {
    LifeBuoyIcon::new()
        .look(Look::new().size_7())
        .into_any_element()
}

fn glyph_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    GLYPH_VARIANTS
}

fn text_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    TEXT_VARIANTS
}

fn travel_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    TRAVEL_TRANSITION
}

fn next_step_of(current: usize) -> usize {
    let next = current + 1;
    next.min(LAST_STEP_INDEX)
}

fn title_of(index: &usize) -> &'static str {
    STEPS[*index].title
}

struct StepIndicator {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(StepIndicator);

impl StepIndicator {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for StepIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div()
            .look(
                Look::new()
                    .bg(theme().primary)
                    .absolute()
                    .inset_0()
                    .rounded_full(),
            )
            .carried(mark)
    }
}

pub struct Dialog20 {
    key: Key,
}

component!(Dialog20);
ndekoui_gpui::default_new!(Dialog20);

#[allow(dead_code)]
impl Dialog20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog20 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let indicator = use_travel_group(window, cx);
        let step_index = use_signal(window, cx, || 0_usize);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let glyph_motion = glyph_variants_of(reduce);
        let text_motion = text_variants_of(reduce);
        let travel_transition = travel_transition_of(reduce);
        let current = step_index();
        let glyphs = use_swap(window, cx, &current, title_of);
        let titles = use_swap(window, cx, &current, title_of);
        let descriptions = use_swap(window, cx, &current, title_of);
        let glyph_rows = glyphs.rows();
        let title_rows = titles.rows();
        let description_rows = descriptions.rows();
        let step_number = current + 1;
        let is_last_step = current == LAST_STEP_INDEX;
        let restart_on_open = {
            let step_index = step_index.clone();
            move |open: bool| {
                if open {
                    step_index.set(0);
                }
            }
        };
        let go_to_next_step = move |_| {
            let next = next_step_of(step_index());
            step_index.set(next);
        };
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let skip_look = button_variants(ButtonVariant::Outline, ButtonSize::Lg);
        let start_look = button_variants(ButtonVariant::Default, ButtonSize::Lg);
        Dialog::new()
            .on_open_change(restart_on_open)
            .child(
                DialogTrigger::new()
                    .look(trigger_look)
                    .child("Start the tour"),
            )
            .child(
                DialogContent::new()
                    .look(Look::new().p_1())
                    .content_look(Look::new().gap_0())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .ring(theme().hairline, theme().border)
                                    .flex()
                                    .h(rems(11.0))
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .children(glyph_rows.into_iter().map(|row| {
                                GlyphRow::new(row.presence, glyph_motion)
                                    .key(row.key)
                                    .index(row.item)
                            })),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_6().px_4().pt_3().pb_4())
                            .child(
                                DialogHeader::new()
                                    .look(Look::new().pr_0())
                                    .child(
                                        DialogTitle::new().look(Look::new().relative()).children(
                                            title_rows.into_iter().map(|row| {
                                                TextRow::new(row.presence, text_motion)
                                                    .key(row.key)
                                                    .text(STEPS[row.item].title)
                                            }),
                                        ),
                                    )
                                    .child(
                                        DialogDescription::new()
                                            .look(Look::new().relative())
                                            .children(description_rows.into_iter().map(|row| {
                                                TextRow::new(row.presence, text_motion)
                                                    .key(row.key)
                                                    .text(STEPS[row.item].description)
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .justify_between()
                                            .gap_4()
                                            .sm(|look| look.flex_row().items_center()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .justify_center()
                                                    .gap_1p5()
                                                    .max_sm(|look| look.order(1)),
                                            )
                                            .children(STEPS.iter().enumerate().map(
                                                |(index, step)| {
                                                    div()
                                                        .id(step.title)
                                                        .look(
                                                            Look::new()
                                                                .bg(theme()
                                                                    .foreground
                                                                    .opacity(0.15))
                                                                .relative()
                                                                .size_1p5()
                                                                .rounded_full(),
                                                        )
                                                        .data("aria-hidden", true)
                                                        .when(index == current, |parent| {
                                                            parent.child(StepIndicator::new(
                                                                indicator,
                                                                travel_transition,
                                                            ))
                                                        })
                                                },
                                            ))
                                            .child(div().look(Look::new().sr_only()).child(
                                                format!("Step {step_number} of {STEP_COUNT}"),
                                            )),
                                    )
                                    .child(
                                        DialogFooter::new()
                                            .child(
                                                DialogClose::new()
                                                    .look(skip_look)
                                                    .child("Skip tour"),
                                            )
                                            .when(is_last_step, |parent| {
                                                parent.child(
                                                    DialogClose::new()
                                                        .look(start_look)
                                                        .child("Get started"),
                                                )
                                            })
                                            .when(!is_last_step, |parent| {
                                                parent.child(
                                                    Button::new()
                                                        .look(Look::new().group("group"))
                                                        .size(ButtonSize::Lg)
                                                        .on_click(go_to_next_step)
                                                        .child("Next")
                                                        .child(
                                                            ArrowRightIcon::new()
                                                                .look(next_arrow_look()),
                                                        ),
                                                )
                                            }),
                                    ),
                            ),
                    ),
            )
    }
}

struct GlyphRow {
    key: Key,
    index: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(GlyphRow);

impl GlyphRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            presence,
            motion,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for GlyphRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            index,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let step = &STEPS[index];
        let lead = (step.style)();
        let look = presence.look();
        let style = cn([lead, look]);
        div()
            .look(cn([style, glyph_plate_look()]))
            .data("aria-hidden", true)
            .child((step.icon)())
            .carried(presence)
    }
}

struct TextRow {
    key: Key,
    text: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(TextRow);

impl TextRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            text: "",
            presence,
            motion,
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }
}

impl RenderOnce for TextRow {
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
