pub mod condensed_bar;
pub mod data;
pub mod header_actions;
pub mod panels;
pub mod session;
pub mod title_editor;

use gpui::{Empty, Role, ScrollEvent as WheelEvent};
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::frames::{BoxProbe, use_box};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CalendarIcon, ListChecksIcon};
use ndekoui_gpui::motion::{ScrollContainer, use_scroll_container};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::chip::Chip;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::tabs::{Tabs, TabsList, TabsPanel, TabsTab};

use self::condensed_bar::CondensedBar;
use self::data::{MEMBERS, PROJECT, TABS, Tab, WORKSPACE};
use self::header_actions::HeaderActions;
use self::panels::{ActivityPanel, FilesPanel, OverviewPanel, TasksPanel};
use self::session::{HeaderAction, LOOP_AFTER_MS, initial, reducer, resting, script};
use self::title_editor::TitleEditor;

const COPIED_FOR_MS: u64 = 1600;

const PROJECT_LINK: &str = "https://morrow.example/projects/harbour-street";

const SHOWN_MEMBERS: usize = 4;

const ARCHIVED: &str = "Archived";

const CONDENSED_BAR_HEIGHT: Pixels = px(48.0);

const EDIT_OR_MORE: &str = "[data-action=\"edit\"], [data-action=\"more\"]";

fn tab_of(value: &str) -> Option<&'static str> {
    let tab = TABS.iter().find(|candidate| candidate.id == value)?;
    Some(tab.id)
}

fn status_label_of(is_archived: bool) -> &'static str {
    if is_archived {
        return ARCHIVED;
    }
    PROJECT.status
}

fn status_color_of(is_archived: bool) -> &'static str {
    if is_archived {
        return "var(--muted-foreground)";
    }
    "var(--success)"
}

fn watch_line_of(is_watching: bool) -> &'static str {
    if is_watching {
        return "You are watching this project";
    }
    "You stopped watching this project"
}

fn archive_line_of(is_archived: bool) -> &'static str {
    if is_archived {
        return "Project archived";
    }
    "Project restored"
}

fn status_labels() -> Vec<String> {
    let current = PROJECT.status.to_string();
    let archived = ARCHIVED.to_string();
    vec![current, archived]
}

/// The title went under the bar that stands in for it.
fn is_title_gone(title: BoxProbe, frame: ScrollContainer) -> bool {
    let line = frame.handle().bounds().top() + CONDENSED_BAR_HEIGHT;
    title.get().is_some_and(|title| title.bottom() <= line)
}

fn count_of(tab: &Tab) -> AnyElement {
    let Some(count) = tab.count else {
        return Empty.into_any_element();
    };
    div()
        .look(
            Look::new()
                .text_color(theme().muted_foreground)
                .text_xs()
                .line_height(rems(1.0))
                .tabular(),
        )
        .child(count.to_string())
        .into_any_element()
}

fn tab_button_of(tab: &'static Tab, pressed: Option<&'static str>) -> AnyElement {
    let control = format!("tab-{}", tab.id);
    let is_pressed = pressed == Some(control.as_str());
    let look = pressed_quiet_of(is_pressed);
    TabsTab::new()
        .key(tab.id)
        .look(look)
        .value(tab.id)
        .child(tab.label)
        .child(count_of(tab))
        .into_any_element()
}

pub struct PageHeaders01 {
    key: Key,
}

component!(PageHeaders01);
ndekoui_gpui::default_new!(PageHeaders01);

#[allow(dead_code)]
impl PageHeaders01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PageHeaders01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let copy_timer = use_timeouts(window, cx);
        let frame = use_scroll_container(window, cx);
        let title_row = use_box(window, cx);
        let is_condensed = is_title_gone(title_row, frame);
        let title = use_signal(window, cx, || PROJECT.title.to_string());
        let is_editing = use_signal(window, cx, || false);
        let is_watching = use_signal(window, cx, || false);
        let is_link_copied = use_signal(window, cx, || false);
        let is_archived = use_signal(window, cx, || false);
        let spoken = use_signal(window, cx, String::new);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let done = f64::from(PROJECT.tasks_done);
        let total = f64::from(PROJECT.tasks_total);
        let progress = done / total;
        let share_done = progress * 100.0;
        let percent = share_done.round();
        let progress_style = Look::new().scale_x(progress as f32);
        let status_label = status_label_of(is_archived());
        let status_color = status_color_of(is_archived());
        let member_count = MEMBERS.len();
        let other_members = member_count - SHOWN_MEMBERS;
        let shown_members = &MEMBERS[..SHOWN_MEMBERS];
        let spoken_text = spoken();
        let message = spoken_unless(is_autoplaying, &spoken_text).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        use_reactive_effect(
            window,
            cx,
            (state.scroll_request, state.scroll_top),
            move |(request, top)| {
                if request == 0 {
                    return;
                }
                frame.glide_to_top(top);
            },
        );
        let yield_to_wheel = {
            let session = session.clone();
            move |_: WheelEvent| {
                if session.is_autoplaying() {
                    session.take_over();
                }
            }
        };
        let pick_tab = {
            let session = session.clone();
            move |value: String| {
                let Some(tab) = tab_of(&value) else {
                    return;
                };
                session.act(HeaderAction::TabPicked { tab });
            }
        };
        let start_editing = use_callback(window, cx, {
            let is_editing = is_editing.clone();
            move |()| {
                frame.glide_to_top(0.0);
                is_editing.set(true);
            }
        });
        let leave_editing = use_callback(window, cx, {
            let is_editing = is_editing.clone();
            move |()| {
                is_editing.set(false);
                page::focus_on(EDIT_OR_MORE);
            }
        });
        let save_title = {
            let leave_editing = leave_editing.clone();
            let spoken = spoken.clone();
            let title = title.clone();
            move |next: String| {
                let line = format!("Project renamed to {next}");
                title.set(next);
                spoken.set(line);
                leave_editing.call(());
            }
        };
        let share = {
            let is_link_copied = is_link_copied.clone();
            let spoken = spoken.clone();
            move |()| {
                spawn({
                    let copy_timer = copy_timer.clone();
                    let is_link_copied = is_link_copied.clone();
                    let spoken = spoken.clone();
                    async move {
                        let link = PROJECT_LINK.to_string();
                        let is_copied = write_text(link).await;
                        if !is_copied {
                            spoken.set("The link could not be copied".to_string());
                            return;
                        }
                        is_link_copied.set(true);
                        spoken.set("Link to the project copied".to_string());
                        copy_timer.schedule(move || is_link_copied.set(false), COPIED_FOR_MS);
                    }
                });
            }
        };
        let toggle_watching = {
            let is_watching = is_watching.clone();
            let spoken = spoken.clone();
            move |()| {
                let next = !is_watching();
                is_watching.set(next);
                let line = watch_line_of(next);
                spoken.set(line.to_string());
            }
        };
        let toggle_archived = {
            let is_archived = is_archived.clone();
            move |()| {
                let next = !is_archived();
                is_archived.set(next);
                let line = archive_line_of(next);
                spoken.set(line.to_string());
            }
        };
        let replay = {
            let session = session.clone();
            move |()| {
                frame.scroll_to_top(0.0);
                session.restart();
            }
        };
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .relative()
                    .flex()
                    .h(vh(100.0))
                    .min_h(rems(36.0))
                    .w_full()
                    .flex_col()
                    .overflow_hidden(),
            )
            .child(
                html::tag()
                    .look(Look::new().relative().min_h_0().flex_1().overflow_y_scroll())
                    .scroller(frame)
                    .on_wheel(yield_to_wheel)
                    .child(
                        div()
                            .look(Look::new().sticky().top_0().z(20).h_0())
                            .child(
                                CondensedBar::new()
                                    .is_shown(is_condensed)
                                    .title(title())
                                    .status_label(status_label)
                                    .status_color(status_color)
                                    .progress(progress)
                                    .on_edit({
                                        let start_editing = start_editing.clone();
                                        move |event| start_editing.call(event)
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(64.0))
                                    .flex_col()
                                    .gap_6()
                                    .px_4()
                                    .pt_5()
                                    .pb_16()
                                    .at_container(px(672.0), |look| look.px_8().pt_8()),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_h_7().items_center().gap_3())
                                            .child(
                                                Breadcrumb::new()
                                                    .look(Look::new().min_w_0().flex_1())
                                                    .child(
                                                        BreadcrumbList::new()
                                                            .child(
                                                                BreadcrumbItem::new()
                                                                    .child(
                                                                        BreadcrumbLink::new()
                                                                            .look(Look::new().flex().items_center().gap_1p5())
                                                                            .href(WORKSPACE.href)
                                                                            .child(
                                                                                CompanyMark::new()
                                                                                    .seed(WORKSPACE.name)
                                                                                    .size(CompanyMarkSize::Sm),
                                                                            )
                                                                            .child(WORKSPACE.name),
                                                                    ),
                                                            )
                                                            .child(BreadcrumbSeparator::new())
                                                            .child(
                                                                BreadcrumbItem::new()
                                                                    .child(
                                                                        BreadcrumbLink::new()
                                                                            .href(WORKSPACE.projects_href)
                                                                            .child("Projects"),
                                                                    ),
                                                            )
                                                            .child(BreadcrumbSeparator::new())
                                                            .child(
                                                                BreadcrumbItem::new()
                                                                    .look(Look::new().min_w_0())
                                                                    .child(
                                                                        BreadcrumbPage::new()
                                                                            .look(Look::new().truncate())
                                                                            .child(title.to_string()),
                                                                    ),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                ReplayButton::new()
                                                    .is_shown(can_replay)
                                                    .on_replay(replay)
                                                    .label("Replay"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().relative().flex().items_start().gap_3())
                                            .map(|parent| {
                                                if is_editing() {
                                                    return parent
                                                        .child(
                                                            TitleEditor::new()
                                                                .title(title())
                                                                .on_save(save_title)
                                                                .on_cancel(move |event| leave_editing.call(event)),
                                                        );
                                                }
                                                parent
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .flex()
                                                                    .min_w_0()
                                                                    .flex_1()
                                                                    .flex_wrap()
                                                                    .items_center()
                                                                    .gap_x_3()
                                                                    .gap_y_2(),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_2xl()
                                                                            .line_height(rems(2.0))
                                                                            .font_weight(FontWeight::SEMIBOLD)
                                                                            .balance()
                                                                            .at_container(
                                                                                px(384.0),
                                                                                |look| look.text_3xl().line_height(rems(2.25)),
                                                                            ),
                                                                    )
                                                                    .child(title.to_string()),
                                                            )
                                                            .child(
                                                                Chip::new()
                                                                    .color(css_color(status_color))
                                                                    .child(
                                                                        WordRoll::new().text(status_label).labels(status_labels()),
                                                                    ),
                                                            ),
                                                    )
                                                    .children(
                                                        HeaderActions::new()
                                                            .is_watching(is_watching())
                                                            .is_link_copied(is_link_copied())
                                                            .is_archived(is_archived())
                                                            .on_edit(move |event| start_editing.call(event))
                                                            .on_share(share)
                                                            .on_watch(toggle_watching)
                                                            .on_archive(toggle_archived)
                                                            .roots(window, cx),
                                                    )
                                            })
                                            .child(title_row.probe()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .flex_wrap()
                                                    .items_center()
                                                    .gap_x_5()
                                                    .gap_y_2()
                                                    .text_size(px(13.0)),
                                            )
                                            .role(Role::List)
                                            .child(
                                                div()
                                                    .look(Look::new().flex().items_center().gap_2())
                                                    .child(
                                                        Avatar::new().look(Look::new().size_5()).seed(PROJECT.lead),
                                                    )
                                                    .child(
                                                        html::inline()
                                                            .child(
                                                                div()
                                                                    .look(Look::new().text_color(theme().foreground))
                                                                    .child(PROJECT.lead),
                                                            )
                                                            .child(" leads"),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().items_center().gap_1p5())
                                                    .child(CalendarIcon::new().look(Look::new().size_4()))
                                                    .child(PROJECT.due),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().items_center().gap_1p5().tabular())
                                                    .child(ListChecksIcon::new().look(Look::new().size_4()))
                                                    .child(
                                                        format!(
                                                            "{} of {} tasks done", PROJECT.tasks_done, PROJECT
                                                            .tasks_total
                                                        ),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().items_center().gap_2())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .flex()
                                                                    .children_look(|look| {
                                                                        look.not_first(|look| look.ml_neg_1p5())
                                                                    }),
                                                            )
                                                            .children(
                                                                shown_members
                                                                    .iter()
                                                                    .map(|name| {
                                                                        Avatar::new()
                                                                            .key(*name)
                                                                            .look(
                                                                                Look::new().ring(px(2.0), theme().background).size_5(),
                                                                            )
                                                                            .seed((*name).to_string())
                                                                    }),
                                                            ),
                                                    )
                                                    .child(
                                                        html::inline()
                                                            .look(Look::new().tabular())
                                                            .child(format!("{member_count} members"))
                                                            .child(
                                                                div()
                                                                    .look(Look::new().sr_only())
                                                                    .child(format!(", {other_members} not shown")),
                                                            ),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_center().gap_3())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .bg(theme().foreground.opacity(0.1))
                                                            .h_1p5()
                                                            .flex_1()
                                                            .overflow_hidden()
                                                            .rounded_full(),
                                                    )
                                                    .role(Role::ProgressIndicator)
                                                    .aria_label("Tasks done")
                                                    .aria_min_numeric_value(0f64)
                                                    .aria_max_numeric_value((PROJECT.tasks_total) as f64)
                                                    .aria_numeric_value((PROJECT.tasks_done) as f64)
                                                    .child(
                                                        div()
                                                            .look(
                                                                cn([
                                                                    progress_style,
                                                                    Look::new()
                                                                        .bg(theme().primary)
                                                                        .h_full()
                                                                        .w_full()
                                                                        .origin(0.0, 0.5)
                                                                        .rounded_full(),
                                                                ]),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .w_9()
                                                            .text_right()
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .tabular(),
                                                    )
                                                    .child(format!("{percent}%")),
                                            ),
                                    ),
                            )
                            .child(
                                Tabs::new()
                                    .look(Look::new().gap_6())
                                    .value(state.tab)
                                    .on_value_change(pick_tab)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .relative()
                                                    .mx_neg_4()
                                                    .overflow_x_scroll()
                                                    .px_4()
                                                    .at_container(px(672.0), |look| look.mx_0().px_0()),
                                            )
                                            .child(
                                                TabsList::new()
                                                    .children(
                                                        TABS.iter().map(|tab| tab_button_of(tab, pressed)),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        TabsPanel::new()
                                            .value("overview")
                                            .child(OverviewPanel::new()),
                                    )
                                    .child(
                                        TabsPanel::new().value("tasks").child(TasksPanel::new()),
                                    )
                                    .child(
                                        TabsPanel::new().value("files").child(FilesPanel::new()),
                                    )
                                    .child(
                                        TabsPanel::new()
                                            .value("activity")
                                            .child(ActivityPanel::new()),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(session.probe())
    }
}
