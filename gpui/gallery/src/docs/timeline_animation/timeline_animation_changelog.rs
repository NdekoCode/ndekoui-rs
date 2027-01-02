use gpui::Role;
use ndekoui_gpui::motion::use_scroll_container;
use ndekoui_gpui::prelude::*;

use crate::components::core::timeline_animation::{TimelineAnimation, TimelineAnimationItem};
use crate::components::ui::avatar::Avatar;

struct Entry {
    date: &'static str,
    title: &'static str,
    author: &'static str,
    changes: &'static [&'static str],
}

const ENTRIES: [Entry; 4] = [
    Entry {
        date: "Oct 28",
        title: "Faster sync on large notebooks",
        author: "Léa Martin",
        changes: &[
            "Notebooks with more than 5,000 notes open in under a second",
            "Sync resumes where it stopped after a lost connection",
        ],
    },
    Entry {
        date: "Oct 14",
        title: "Templates for meeting notes",
        author: "Kofi Mensah",
        changes: &[
            "Agenda, decisions and follow-ups in one template",
            "Attendees are filled in from the calendar event",
        ],
    },
    Entry {
        date: "Sep 30",
        title: "Keyboard shortcuts you can change",
        author: "Ana Duarte",
        changes: &[
            "Every command can take a shortcut of your choice",
            "Conflicts are shown before you save",
            "Shortcuts sync between the desktop and the web",
        ],
    },
    Entry {
        date: "Sep 12",
        title: "Dark mode for printed notes",
        author: "Tomás Reyes",
        changes: &["Exports keep light colours, whatever the theme on screen"],
    },
];

fn bullet_look() -> Look {
    Look::new()
        .absolute()
        .left(rems(-0.75))
        .using(|look, vars| look.top(vars.lh(0.5) - px(2.5)))
        .size(px(5.0))
        .rounded_full()
        .bg(theme().muted_foreground)
}

fn change_line(change: &'static str) -> AnyElement {
    div()
        .id(change)
        .look(Look::new().relative())
        .role(Role::ListItem)
        .child(div().look(bullet_look()))
        .child(change)
        .into_any_element()
}

fn entry_item(entry: Entry) -> AnyElement {
    let changes = entry.changes.iter().copied().map(change_line);

    TimelineAnimationItem::new()
        .key(entry.title)
        .look(Look::new().pb_12())
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.5))
                        .tabular(),
                )
                .child(entry.date),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().foreground)
                        .mt_1()
                        .text_sm()
                        .line_height(rems(1.25))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(entry.title),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .mt_2()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .pl_4()
                        .text_size(px(13.0)),
                )
                .role(Role::List)
                .children(changes),
        )
        .child(
            div()
                .look(Look::new().mt_3().flex().items_center().gap_2())
                .child(Avatar::new().look(Look::new().size_5()).seed(entry.author))
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(entry.author),
                ),
        )
        .into_any_element()
}

pub struct TimelineAnimationChangelog {
    key: Key,
}

component!(TimelineAnimationChangelog);
ndekoui_gpui::default_new!(TimelineAnimationChangelog);

#[allow(dead_code)]
impl TimelineAnimationChangelog {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TimelineAnimationChangelog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let container_ref = use_scroll_container(window, cx);

        div()
            .id("scroller")
            .track_scroll(&container_ref.handle())
            .look(
                Look::new()
                    .relative()
                    .h(px(460.0))
                    .w_full()
                    .overflow_y_scroll()
                    .rounded(theme().radius_xl)
                    .px_6()
                    .sm(|look| look.px_10()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(px(180.0))
                            .flex_col()
                            .justify_end()
                            .gap_1()
                            .pb_8(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .text_base()
                                    .line_height(rems(1.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child("Changelog"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("What shipped in Quillnote this autumn"),
                    ),
            )
            .child(
                TimelineAnimation::new()
                    .look(Look::new().max_w(rems(28.0)))
                    .container_ref(container_ref)
                    .children(ENTRIES.into_iter().map(entry_item)),
            )
            .child(div().look(Look::new().h(px(240.0))))
    }
}
