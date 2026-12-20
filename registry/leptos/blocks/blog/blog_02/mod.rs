pub mod article_body;
pub mod contents;
pub mod data;
pub mod post_actions;
pub mod session;

use leptos::ev;
use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, ScrollBehavior, ScrollToOptions};
use ndekoui_leptos::aria_interactions::focus_without_scrolling;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::icons::{ArrowLeftIcon, ArrowRightIcon};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::FOCUS_RING;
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
use self::data::{BLOG, NEXT, POST, PREVIOUS, RELATED, Related, SECTIONS};
use self::post_actions::PostActions;
use self::session::{LOOP_AFTER_MS, PostAction, TOP, initial, reducer, resting, script};

/// A heading counts as read once it rises above this line of the frame.
const READ_LINE_PX: f64 = 96.0;

/// Where a heading lands after a jump: under the line, clear of the bar on phones.
const LANDING_PX: f64 = 64.0;

const COPIED_FOR_MS: u64 = 1600;

const NO_PROGRESS: &str = "transform:scaleX(0)";

const FIRST_SECTION: &str = SECTIONS[0].id;

const LAST_SECTION: &str = SECTIONS[SECTIONS.len() - 1].id;

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const NEIGHBOUR: &str =
    "group hover:bg-foreground/[0.02] flex flex-col gap-1 p-4 transition-colors duration-100";

const NEXT_END: &str = "@lg:items-end @lg:text-end";

const RELATED_LINK: &str = "group hover:bg-foreground/[0.03] -mx-2 flex items-center gap-3 rounded-lg px-2 py-2.5 transition-colors duration-100";

/// The id a heading carries in the page, unique for each copy of the block.
fn heading_id_of(base_id: &str, section_id: &str) -> String {
    format!("{base_id}-{section_id}")
}

fn is_at_end_of(frame: &Element) -> bool {
    let bottom = frame.scroll_top() + frame.client_height();
    let end = frame.scroll_height() - 1;
    bottom >= end
}

/// The post ends before its last heading can rise to the read line, so the end of the frame marks
/// it.
fn read_heading_of(frame: &Element) -> &'static str {
    if is_at_end_of(frame) {
        return LAST_SECTION;
    }
    let frame_top = frame.get_bounding_client_rect().top();
    let mut active = FIRST_SECTION;
    for section in SECTIONS {
        let selector = format!("[data-heading=\"{}\"]", section.id);
        let found = frame.query_selector(&selector).ok().flatten();
        let Some(heading) = found else {
            continue;
        };
        let top = heading.get_bounding_client_rect().top() - frame_top;
        let is_read = top <= READ_LINE_PX;
        if is_read {
            active = section.id;
        }
    }
    active
}

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
}

fn share_read_of(frame: &Element) -> f64 {
    let range = frame.scroll_height() - frame.client_height();
    if range <= 0 {
        return 0.0;
    }
    let scrolled = f64::from(frame.scroll_top());
    scrolled / f64::from(range)
}

/// Scrolls the frame to the heading of `section_id`, or to the top, and gives back the heading.
fn scroll_frame_to(
    frame: &Element,
    section_id: &str,
    should_reduce_motion: bool,
) -> Option<HtmlElement> {
    let options = ScrollToOptions::new();
    let behavior = scroll_behavior_of(should_reduce_motion);
    options.set_behavior(behavior);
    if section_id == TOP {
        options.set_top(0.0);
        frame.scroll_to_with_scroll_to_options(&options);
        return None;
    }
    let selector = format!("[data-heading=\"{section_id}\"]");
    let found = frame.query_selector(&selector).ok().flatten()?;
    let heading = found.dyn_into::<HtmlElement>().ok()?;
    let heading_top = heading.get_bounding_client_rect().top();
    let frame_top = frame.get_bounding_client_rect().top();
    let scrolled = f64::from(frame.scroll_top());
    let top = heading_top - frame_top + scrolled - LANDING_PX;
    options.set_top(top);
    frame.scroll_to_with_scroll_to_options(&options);
    Some(heading)
}

fn related_row_of(post: &'static Related) -> impl IntoView + use<> {
    let line = format!("{} · {} · {} min read", post.topic, post.date, post.minutes);
    let class = cn(&[RELATED_LINK, FOCUS_RING]);
    view! {
        <li>
            <a href=post.href class=class>
                <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <span class="truncate text-[13px] font-medium">{post.title}</span>
                    <span class="text-muted-foreground text-xs tabular-nums">{line}</span>
                </span>
                <ArrowRightIcon class="text-muted-foreground size-4 shrink-0 transition-transform duration-100 group-hover:translate-x-0.5" />
            </a>
        </li>
    }
}

/// A blog post in a reading frame: a line that fills as the reader goes down, contents that follow
/// the section being read and jump to any other, a link to copy and share, and the posts around it.
#[component]
pub fn Blog02() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let pressed = session.pressed;
    let act = session.act;
    let restart = session.restart;
    let take_over = session.take_over;
    let should_reduce_motion = use_prefers_reduced_motion();
    let base_id = use_id();
    let frame_ref = NodeRef::<Div>::new();
    let progress_ref = NodeRef::<Span>::new();
    let pending_frame = StoredValue::new(None::<AnimationFrameRequestHandle>);
    let active_id = RwSignal::new(FIRST_SECTION);
    let copy_timer = use_timeouts();
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        spoken_unless(is_autoplaying.get(), &spoken).to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let read_request = Memo::new(move |_| state.with(|state| state.read_request));
    let read_to = Memo::new(move |_| state.with(|state| state.read_to));
    let is_link_copied = Memo::new(move |_| state.with(|state| state.is_link_copied));
    let is_copy_pressed = Signal::derive(move || pressed.get() == Some("copy-link"));
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let request = read_request.get();
        let heading = read_to.get();
        let should_reduce = should_reduce_motion.get();
        if request == 0 {
            return;
        }
        let Some(frame) = frame_ref.get_untracked() else {
            return;
        };
        scroll_frame_to(&frame, heading, should_reduce);
    });
    Effect::new(move |_| {
        let is_copied = is_link_copied.get();
        copy_timer.clear_all();
        if !is_copied {
            return;
        }
        copy_timer.schedule(move || act.run(PostAction::CopyReset), COPIED_FOR_MS);
    });
    on_cleanup(move || {
        let handle = pending_frame.try_get_value().flatten();
        if let Some(handle) = handle {
            handle.cancel();
        }
    });
    let measure_reading = move || {
        pending_frame.set_value(None);
        let Some(frame) = frame_ref.get_untracked() else {
            return;
        };
        let Some(bar) = progress_ref.get_untracked() else {
            return;
        };
        let share = share_read_of(&frame);
        let transform = format!("scaleX({share})");
        let style = HtmlElement::style(&bar);
        let _ = style.set_property("transform", &transform);
        let read_id = read_heading_of(&frame);
        let is_new = active_id.get_untracked() != read_id;
        if is_new {
            active_id.set(read_id);
        }
    };
    // The line and the contents follow the scroll at most once a frame, without a render for the
    // line.
    let follow_reading = move |_: ev::Event| {
        let is_waiting = pending_frame.with_value(Option::is_some);
        if is_waiting {
            return;
        }
        let handle = request_animation_frame_with_handle(measure_reading).ok();
        pending_frame.set_value(handle);
    };
    let yield_to_wheel = move |_: ev::WheelEvent| {
        if is_autoplaying.get_untracked() {
            take_over.run(());
        }
    };
    // A jump also hands the focus to the heading, so the keyboard reads on from there.
    let jump_to = Callback::new(move |section_id: &'static str| {
        let Some(frame) = frame_ref.get_untracked() else {
            return;
        };
        let should_reduce = should_reduce_motion.get_untracked();
        let heading = scroll_frame_to(&frame, section_id, should_reduce);
        if let Some(heading) = heading {
            focus_without_scrolling(&heading);
        }
    });
    let copy_link = Callback::new(move |()| {
        spawn_local(async move {
            let is_copied = write_text(POST.link).await;
            if !is_copied {
                return;
            }
            act.try_run(PostAction::LinkCopied);
        });
    });
    let replay = Callback::new(move |()| {
        if let Some(frame) = frame_ref.get_untracked() {
            frame.set_scroll_top(0);
        }
        restart.run(());
    });
    let related_id = format!("{base_id}-related");
    let reading_time = format!(" · {} min read", POST.minutes);
    let previous_class = cn(&[CARD, NEIGHBOUR, FOCUS_RING]);
    let next_class = cn(&[CARD, NEIGHBOUR, NEXT_END, FOCUS_RING]);
    let related_rows = RELATED.iter().map(related_row_of);
    let related_rows = related_rows.collect_view();
    // Parts as `AnyView`, so the page's view type stays shallow enough to compile.
    let top_bar = view! {
        <div class="flex min-h-16 items-center gap-3">
            <Breadcrumb attr:class="min-w-0 flex-1">
                <BreadcrumbList>
                    <BreadcrumbItem>
                        <BreadcrumbLink href=BLOG.blog_href class="flex items-center gap-1.5">
                            <CompanyMark seed=BLOG.company.to_string() size=CompanyMarkSize::Sm />
                            "Field notes"
                        </BreadcrumbLink>
                    </BreadcrumbItem>
                    <BreadcrumbSeparator />
                    <BreadcrumbItem>
                        <BreadcrumbLink href=BLOG.topic_href>{POST.topic}</BreadcrumbLink>
                    </BreadcrumbItem>
                </BreadcrumbList>
            </Breadcrumb>
            <ReplayButton is_shown=can_replay on_replay=replay label="Replay" />
        </div>
    }
    .into_any();
    let header = view! {
        <header class="flex flex-col gap-5 pt-2">
            <h1 class="text-2xl font-semibold text-balance @sm:text-3xl">{POST.title}</h1>
            <p class="text-muted-foreground text-lg leading-8 text-pretty">{POST.lead}</p>
            <div class="flex flex-wrap items-center gap-x-4 gap-y-3">
                <div class="flex min-w-0 flex-1 items-center gap-3">
                    <Avatar seed=POST.author class="size-9" />
                    <div class="flex min-w-0 flex-col">
                        <p class="truncate text-[13px] font-medium">{POST.author}</p>
                        <p class="text-muted-foreground truncate text-xs tabular-nums">
                            <time datetime=POST.iso_date>{POST.date}</time>
                            {reading_time}
                        </p>
                    </div>
                </div>
                <PostActions
                    is_link_copied=is_link_copied
                    is_copy_pressed=is_copy_pressed
                    on_copy=copy_link
                />
            </div>
        </header>
    }
    .into_any();
    let neighbours = view! {
        <nav aria-label="More posts" class="grid gap-3 pt-4 @lg:grid-cols-2">
            <a href=PREVIOUS.href class=previous_class>
                <span class="text-muted-foreground flex items-center gap-1 text-xs">
                    <ArrowLeftIcon class="size-3.5 transition-transform duration-100 group-hover:-translate-x-0.5" />
                    "Previous"
                </span>
                <span class="text-sm font-medium text-pretty">{PREVIOUS.title}</span>
            </a>
            <a href=NEXT.href class=next_class>
                <span class="text-muted-foreground flex items-center gap-1 text-xs">
                    "Next"
                    <ArrowRightIcon class="size-3.5 transition-transform duration-100 group-hover:translate-x-0.5" />
                </span>
                <span class="text-sm font-medium text-pretty">{NEXT.title}</span>
            </a>
        </nav>
    }
    .into_any();
    let labelled_by = related_id.clone();
    let related = view! {
        <section aria-labelledby=labelled_by class="flex flex-col gap-3">
            <h2 id=related_id class="text-[13px] font-medium">
                "Related posts"
            </h2>
            <ul class="flex flex-col">{related_rows}</ul>
        </section>
    }
    .into_any();
    let article = view! {
        <article class="flex min-w-0 flex-col gap-8">
            {header}
            <OnThisPage active_id=active_id base_id=base_id.clone() on_jump=jump_to />
            <ArticleBody base_id=base_id.clone() />
            {neighbours}
            {related}
        </article>
    }
    .into_any();
    let aside = view! {
        <aside class="hidden @3xl:block">
            <div class="sticky top-8 pt-2">
                <TableOfContents
                    active_id=active_id
                    base_id=base_id
                    on_jump=jump_to
                    pressed=pressed
                />
            </div>
        </aside>
    }
    .into_any();
    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=session.node_ref
                class="bg-background text-foreground @container relative flex h-dvh min-h-[36rem] w-full flex-col overflow-hidden"
            >
                <span
                    node_ref=progress_ref
                    aria-hidden="true"
                    style=NO_PROGRESS
                    class="bg-primary pointer-events-none absolute inset-x-0 top-0 z-30 h-0.5 origin-left"
                ></span>
                <div
                    node_ref=frame_ref
                    on:scroll=follow_reading
                    on:wheel=yield_to_wheel
                    class="relative min-h-0 flex-1 overflow-y-auto overscroll-contain"
                >
                    <div class="mx-auto max-w-5xl px-4 pb-16 @2xl:px-8">
                        {top_bar}
                        <div class="grid gap-10 @3xl:grid-cols-[minmax(0,1fr)_13rem] @3xl:gap-14">
                            {article}
                            {aside}
                        </div>
                    </div>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
