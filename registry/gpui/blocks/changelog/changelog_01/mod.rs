pub mod data;
pub mod release_entry;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonVariant};

use self::data::{PAGE_SIZE, RELEASES, Release, SECTION};
use self::release_entry::{ReleaseEntry, release_anchor_of};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const PRESENCE_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    y: Some(8.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    y: Some(0.0),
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

const PRESENCE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: HIDDEN,
    animate: SHOWN,
    exit: SHOWN,
    transition: PRESENCE_TRANSITION,
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_SHOWN,
    transition: PRESENCE_TRANSITION,
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

fn presence_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    PRESENCE_VARIANTS
}

fn shown_count_label_of(shown: usize, total: usize) -> String {
    if total == 1 {
        return "Showing the only release".to_string();
    }
    format!("Showing {shown} of {total} releases")
}

fn next_count_of(count: usize) -> usize {
    let next = count + PAGE_SIZE;
    next.min(RELEASES.len())
}

fn visible_releases_of(count: usize) -> Vec<Release> {
    let shown = &RELEASES[..count];
    shown.to_vec()
}

fn focus_by_id(id: String) {
    page::focus_id(&id);
}

struct ReleaseRow {
    key: Key,
    release: Release,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(ReleaseRow);

impl ReleaseRow {
    #[track_caller]
    pub fn new(release: Release, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            release,
            presence,
            motion,
        }
    }
}

impl RenderOnce for ReleaseRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            release,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(presence.look())
            .child(ReleaseEntry::new(release))
            .carried(presence)
    }
}

pub struct Changelog01 {
    key: Key,
}

component!(Changelog01);
ndekoui_gpui::default_new!(Changelog01);

#[allow(dead_code)]
impl Changelog01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Changelog01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let visible_count = use_signal(window, cx, || PAGE_SIZE);
        let focus_target_id: Signal<Option<String>> = use_signal(window, cx, || None);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let presence_variants = presence_variants_of(should_reduce_motion());
        let count = visible_count();
        let visible_releases = visible_releases_of(count);
        let has_more = count < RELEASES.len();
        let shown_count_label = shown_count_label_of(count, RELEASES.len());
        let count_value = count as f64;

        use_effect(window, cx, {
            let focus_target_id = focus_target_id.clone();
            move || {
                let target = focus_target_id();
                let Some(id) = target else {
                    return;
                };
                focus_by_id(id);
            }
        });

        let load_more = move |_: ClickEvent| {
            let Some(first_new_release) = RELEASES.get(count) else {
                return;
            };
            let next_count = next_count_of(count);
            let anchor = release_anchor_of(first_new_release.version);
            visible_count.set(next_count);
            focus_target_id.set(Some(anchor));
        };
        let list = use_presence_list(
            window,
            cx,
            &visible_releases,
            |release: &Release| release.version,
            PresenceMode::Sync,
        );
        let rows = list.rows();

        div()
            .look(
                Look::new()
                    .px_4()
                    .py_16()
                    .sm(|look| look.px_6().py_24())
                    .lg(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(56.0))
                            .flex_col()
                            .gap_12(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .md(|look| look.pl_48()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .sm(|look| look.text_3xl().line_height(rems(2.25))),
                                    )
                                    .child(SECTION.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(SECTION.description),
                            ),
                    )
                    .child(
                        AnimatedSize::new().child(
                            div()
                                .look(Look::new().flex().flex_col().gap(rems(3.5)))
                                .role(Role::List)
                                .children(rows.into_iter().map(|row| {
                                    ReleaseRow::new(row.item, row.presence, presence_variants)
                                        .key(row.key)
                                })),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .items_start()
                                    .gap_3()
                                    .md(|look| look.pl_48()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(
                                        WordRoll::new().text(shown_count_label).value(count_value),
                                    ),
                            )
                            .when(has_more, |parent| {
                                parent.child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .on_click(load_more)
                                        .child("Load more releases"),
                                )
                            }),
                    ),
            )
    }
}
