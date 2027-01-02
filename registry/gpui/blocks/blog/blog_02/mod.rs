pub mod article_body;
pub mod contents;
pub mod data;
pub mod post_actions;
pub mod session;

use gpui::{Role, ScrollEvent as WheelEvent};
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::html;
use ndekoui_gpui::html::ScrollEvent;
use ndekoui_gpui::icons::{ArrowLeftIcon, ArrowRightIcon};
use ndekoui_gpui::motion::{ScrollContainer, use_scroll_container};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbSeparator,
};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::article_body::ArticleBody;
use self::contents::{OnThisPage, TableOfContents};
use self::data::{BLOG, NEXT, POST, PREVIOUS, RELATED, Related, SECTIONS, Section};
use self::post_actions::PostActions;
use self::session::{LOOP_AFTER_MS, PostAction, TOP, initial, reducer, resting, script};

const COPIED_FOR_MS: u64 = 1600;

const FIRST_SECTION: &str = SECTIONS[0].id;

const LAST_SECTION: &str = SECTIONS[SECTIONS.len() - 1].id;

/// A section is read once its heading is this close to the top of the frame.
const READING_LINE: Pixels = px(96.0);

const HEADING_GAP_PX: f64 = 64.0;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn neighbour_look() -> Look {
    Look::new()
        .group("group")
        .flex()
        .flex_col()
        .gap_1()
        .p_4()
        .transition(Moves::COLORS, 100, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.02)))
}

fn next_end_look() -> Look {
    Look::new().at_container(px(512.0), |look| look.items_end().text_right())
}

fn related_link_look() -> Look {
    Look::new()
        .group("group")
        .mx_neg_2()
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2()
        .py_2p5()
        .transition(Moves::COLORS, 100, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn heading_id_of(base_id: &str, section_id: &str) -> String {
    format!("{base_id}-{section_id}")
}

/// Brings a section under the edge of the frame. The top of the page is not a section.
fn read_from(frame: ScrollContainer, base_id: &str, section_id: &str) {
    if section_id == TOP {
        frame.glide_to_top(0.0);
        return;
    }
    let heading_id = heading_id_of(base_id, section_id);
    page::start_on(&heading_id, HEADING_GAP_PX, true);
}

fn section_read_in(frame: ScrollContainer, base_id: &str) -> &'static str {
    let is_at_end = frame.scroll_top() >= frame.max_scroll_top() - 1.0;
    if is_at_end {
        return LAST_SECTION;
    }
    let line = frame.handle().bounds().top() + READING_LINE;
    let is_passed = |section: &&Section| {
        let heading = page::place_of(&heading_id_of(base_id, section.id));
        heading.is_some_and(|heading| heading.top() <= line)
    };
    let passed = SECTIONS.iter().filter(is_passed);
    passed.last().map_or(FIRST_SECTION, |section| section.id)
}

fn related_row_of(post: &'static Related) -> AnyElement {
    let look = cn([related_link_look(), focus_ring()]);
    div()
        .id(post.href)
        .child(
            html::anchor()
                .look(look)
                .href(post.href)
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(post.title),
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
                                .child(format!(
                                    "{} · {} · {} min read",
                                    post.topic, post.date, post.minutes
                                )),
                        ),
                )
                .child(
                    ArrowRightIcon::new().look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .size_4()
                            .flex_shrink_0()
                            .transition(Moves::MOVE, 100, Curve::Default)
                            .group_hover("group", |look| look.translate_x(rems(0.125))),
                    ),
                ),
        )
        .into_any_element()
}

pub struct Blog02 {
    key: Key,
}

component!(Blog02);
ndekoui_gpui::default_new!(Blog02);

#[allow(dead_code)]
impl Blog02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Blog02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let frame = use_scroll_container(window, cx);
        let share_read = use_signal(window, cx, || 0.0);
        let base_id = use_id(window, cx);
        let active_id = use_signal(window, cx, || FIRST_SECTION);
        let copy_timer = use_timeouts(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let is_copy_pressed = pressed == Some("copy-link");
        let read_base_id = base_id.clone();
        use_reactive_effect(
            window,
            cx,
            (state.read_request, state.read_to),
            move |(request, heading)| {
                if request > 0 {
                    read_from(frame, &read_base_id, heading);
                }
            },
        );
        let follow_base_id = base_id.clone();
        let follow_reading = move |_: ScrollEvent| {
            share_read.set(frame.y_progress() as f32);
            active_id.set(section_read_in(frame, &follow_base_id));
        };
        use_reactive_effect(window, cx, (state.is_link_copied,), {
            let session = session.clone();
            move |(is_copied,)| {
                copy_timer.clear_all();
                if !is_copied {
                    return;
                }
                copy_timer.schedule(
                    {
                        let session = session.clone();
                        move || session.act(PostAction::CopyReset)
                    },
                    COPIED_FOR_MS,
                );
            }
        });
        let jump_base_id = base_id.clone();
        let jump_to = move |section_id: &'static str| {
            read_from(frame, &jump_base_id, section_id);
            page::focus_id(&heading_id_of(&jump_base_id, section_id));
        };
        let copy_link = {
            let session = session.clone();
            move |()| {
                spawn({
                    let session = session.clone();
                    async move {
                        let link = POST.link.to_string();
                        let is_copied = write_text(link).await;
                        if !is_copied {
                            return;
                        }
                        session.act(PostAction::LinkCopied);
                    }
                });
            }
        };
        let replay = {
            let session = session.clone();
            move |()| {
                frame.scroll_to_top(0.0);
                session.restart();
            }
        };
        let yield_to_wheel = {
            let session = session.clone();
            move |_: WheelEvent| {
                if session.is_autoplaying() {
                    session.take_over();
                }
            }
        };
        let own_previous_look = cn([card_look(), neighbour_look(), focus_ring()]);
        let own_next_look = cn([card_look(), neighbour_look(), next_end_look(), focus_ring()]);
        ClockGate::new()
            .is_active(session.is_in_view())
            .child(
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
                        div()
                            .look(
            Look::new()
                .bg(theme().primary)
                .pointer_events_none()
                .absolute()
                .left_0()
                .right_0()
                .top_0()
                .z(30)
                .h_0p5()
                .origin(0.0, 0.5)
                .scale_x(share_read()),
        ),
                    )
                    .child(
                        html::tag()
                            .look(
                                Look::new()
                                    .relative()
                                    .min_h_0()
                                    .flex_1()
                                    .overflow_y_scroll(),
                            )
                            .scroller(frame)
                            .on_scroll(follow_reading)
                            .on_wheel(yield_to_wheel)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mx_auto()
                                            .max_w(rems(64.0))
                                            .px_4()
                                            .pb_16()
                                            .at_container(px(672.0), |look| look.px_8()),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_h_16().items_center().gap_3())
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
                                                                            .href(BLOG.blog_href)
                                                                            .child(
                                                                                CompanyMark::new()
                                                                                    .seed(BLOG.company)
                                                                                    .size(CompanyMarkSize::Sm),
                                                                            )
                                                                            .child("Field notes"),
                                                                    ),
                                                            )
                                                            .child(BreadcrumbSeparator::new())
                                                            .child(
                                                                BreadcrumbItem::new()
                                                                    .child(
                                                                        BreadcrumbLink::new()
                                                                            .href(BLOG.topic_href)
                                                                            .child(POST.topic),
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
                                            .look(
                                                Look::new()
                                                    .grid()
                                                    .gap_10()
                                                    .at_container(
                                                        px(768.0),
                                                        |look| {
                                                            look
                                                                .grid_columns(&[Track::Fr(1.0), Track::Rem(13.0)])
                                                                .gap(rems(3.5))
                                                        },
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().min_w_0().flex_col().gap_8())
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().flex_col().gap_5().pt_2())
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
                                                                    .child(POST.title),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .text_lg()
                                                                            .line_height(rems(2.0)),
                                                                    )
                                                                    .child(POST.lead),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .flex()
                                                                            .flex_wrap()
                                                                            .items_center()
                                                                            .gap_x_4()
                                                                            .gap_y_3(),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new().flex().min_w_0().flex_1().items_center().gap_3(),
                                                                            )
                                                                            .child(
                                                                                Avatar::new().look(Look::new().size_9()).seed(POST.author),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .look(Look::new().flex().min_w_0().flex_col())
                                                                                    .child(
                                                                                        div()
                                                                                            .look(
                                                                                                Look::new()
                                                                                                    .truncate()
                                                                                                    .text_size(px(13.0))
                                                                                                    .font_weight(FontWeight::MEDIUM),
                                                                                            )
                                                                                            .child(POST.author),
                                                                                    )
                                                                                    .child(
                                                                                        div()
                                                                                            .look(
                                                                                                Look::new()
                                                                                                    .text_color(theme().muted_foreground)
                                                                                                    .truncate()
                                                                                                    .text_xs()
                                                                                                    .line_height(rems(1.0))
                                                                                                    .tabular(),
                                                                                            )
                                                                                            .child(format!(
                                                                                                "{} · {} min read",
                                                                                                POST.date, POST.minutes
                                                                                            )),
                                                                                    ),
                                                                            ),
                                                                    )
                                                                    .child(
                                                                        PostActions::new()
                                                                            .is_link_copied(state.is_link_copied)
                                                                            .is_copy_pressed(is_copy_pressed)
                                                                            .on_copy(copy_link),
                                                                    ),
                                                            ),
                                                    )
                                                    .child(
                                                        OnThisPage::new()
                                                            .active_id(active_id())
                                                            .base_id(base_id.clone())
                                                            .on_jump(jump_to.clone()),
                                                    )
                                                    .child(ArticleBody::new().base_id(base_id.clone()))
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .grid()
                                                                    .gap_3()
                                                                    .pt_4()
                                                                    .at_container(px(512.0), |look| look.grid_cols(2)),
                                                            )
                                                            .role(Role::Navigation)
                                                            .aria_label("More posts")
                                                            .child(
                                                                html::anchor()
                                                                    .look(own_previous_look)
                                                                    .href(PREVIOUS.href)
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().muted_foreground)
                                                                                    .flex()
                                                                                    .items_center()
                                                                                    .gap_1()
                                                                                    .text_xs()
                                                                                    .line_height(rems(1.0)),
                                                                            )
                                                                            .child(
                                                                                ArrowLeftIcon::new()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .size_3p5()
                                                                                            .transition(Moves::MOVE, 100, Curve::Default)
                                                                                            .group_hover("group", |look| look.translate_x(rems(-0.125))),
                                                                                    ),
                                                                            )
                                                                            .child("Previous"),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_sm()
                                                                                    .line_height(rems(1.25))
                                                                                    .font_weight(FontWeight::MEDIUM),
                                                                            )
                                                                            .child(PREVIOUS.title),
                                                                    ),
                                                            )
                                                            .child(
                                                                html::anchor()
                                                                    .look(own_next_look)
                                                                    .href(NEXT.href)
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().muted_foreground)
                                                                                    .flex()
                                                                                    .items_center()
                                                                                    .gap_1()
                                                                                    .text_xs()
                                                                                    .line_height(rems(1.0)),
                                                                            )
                                                                            .child("Next")
                                                                            .child(
                                                                                ArrowRightIcon::new()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .size_3p5()
                                                                                            .transition(Moves::MOVE, 100, Curve::Default)
                                                                                            .group_hover("group", |look| look.translate_x(rems(0.125))),
                                                                                    ),
                                                                            ),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_sm()
                                                                                    .line_height(rems(1.25))
                                                                                    .font_weight(FontWeight::MEDIUM),
                                                                            )
                                                                            .child(NEXT.title),
                                                                    ),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().flex_col().gap_3())
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_size(px(13.0))
                                                                            .font_weight(FontWeight::MEDIUM),
                                                                    )
                                                                    .child("Related posts"),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(Look::new().flex().flex_col())
                                                                    .role(Role::List)
                                                                    .children(RELATED.iter().map(|post| related_row_of(post))),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .hidden()
                                                            .at_container(px(768.0), |look| look.block()),
                                                    )
                                                    .role(Role::Complementary)
                                                    .child(
                                                        div()
                                                            .look(Look::new().sticky().top_8().pt_2())
                                                            .child(
                                                                TableOfContents::new()
                                                                    .active_id(active_id())
                                                                    .base_id(base_id.clone())
                                                                    .on_jump(jump_to.clone())
                                                                    .when_some(
                                                                        pressed,
                                                                        |parent, pressed| parent.pressed(pressed),
                                                                    ),
                                                            ),
                                                    ),
                                            ),
                                    ),
                            ),
                    )
                    .child(LiveRegion::new().message(message))
                    .child(session.probe()),
            )
    }
}
