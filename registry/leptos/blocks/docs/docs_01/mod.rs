pub mod copy_page;
pub mod data;
pub mod docs_nav;
pub mod install;
pub mod matching;
pub mod on_this_page;
pub mod page_text;
pub mod session;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::js_sys::Array;
use leptos::web_sys::{Element, HtmlElement, ResizeObserver, ScrollBehavior, ScrollToOptions, Url};
use ndekoui_leptos::aria_interactions::focus_without_scrolling;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::icons::{ArrowLeftIcon, ArrowRightIcon, MenuIcon, TriangleAlertIcon};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::copy_page::CopyPage;
use self::data::{
    CHECK_CODE, CHECK_TEXT, DOCS, HEADINGS, KEY_CODE, KEYS_TEXT, KEYS_WARNING, Manager, NEXT,
    NEXT_STEPS, NavItem, PAGE, PREVIOUS, REQUIREMENTS,
};
use self::docs_nav::DocsNav;
use self::install::{CodeLine, Install, init_command_of};
use self::on_this_page::OnThisPage;
use self::page_text::{TextFormat, page_text_of};
use self::session::{
    DocsAction, InstallTab, LOOP_AFTER_MS, TOP, initial, reducer, resting, script,
};

/// A heading counts as read once it rises above this line of the frame.
const READ_LINE_PX: f64 = 96.0;

/// Where a heading lands after a jump, just under the read line.
const LANDING_PX: f64 = 64.0;

const COPIED_FOR_MS: u64 = 1600;

/// The width of the `@3xl` container step, where the sidebar takes the place of the sheet.
const SIDEBAR_FROM_PX: i32 = 768;

const FIRST_HEADING: &str = HEADINGS[0].id;

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const NEIGHBOUR: &str =
    "group hover:bg-foreground/[0.02] flex flex-col gap-1 p-4 transition-colors duration-100";

const NEXT_END: &str = "@lg:items-end @lg:text-end";

const NEXT_STEP: &str = "group text-primary-ink inline-flex items-center gap-1.5 rounded-sm py-1 text-[15px] font-medium underline-offset-4 hover:underline";

const HEADING: &str = "rounded-sm text-xl font-semibold text-balance";

const HOME_LINK: &str = "flex items-center gap-2 rounded-md text-sm font-semibold";

/// The id a heading carries in the page, unique for each copy of the block.
fn heading_id_of(base_id: &str, heading_id: &str) -> String {
    format!("{base_id}-{heading_id}")
}

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
}

fn read_heading_of(frame: &Element) -> &'static str {
    let frame_top = frame.get_bounding_client_rect().top();
    let mut active = FIRST_HEADING;
    for heading in HEADINGS {
        let selector = format!("[data-heading=\"{}\"]", heading.id);
        let found = frame.query_selector(&selector).ok().flatten();
        let Some(element) = found else {
            continue;
        };
        let top = element.get_bounding_client_rect().top() - frame_top;
        let is_read = top <= READ_LINE_PX;
        if is_read {
            active = heading.id;
        }
    }
    active
}

fn title_of_heading(heading_id: &str) -> &'static str {
    let heading = HEADINGS.iter().find(|candidate| candidate.id == heading_id);
    let Some(heading) = heading else {
        return "";
    };
    heading.title
}

/// Scrolls the frame to the heading of `heading_id`, or to the top, and gives back the heading.
fn scroll_frame_to(
    frame: &Element,
    heading_id: &str,
    should_reduce_motion: bool,
) -> Option<HtmlElement> {
    let options = ScrollToOptions::new();
    let behavior = scroll_behavior_of(should_reduce_motion);
    options.set_behavior(behavior);
    if heading_id == TOP {
        options.set_top(0.0);
        frame.scroll_to_with_scroll_to_options(&options);
        return None;
    }
    let selector = format!("[data-heading=\"{heading_id}\"]");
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

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let Ok(Some(target)) = root.query_selector(selector) else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

/// Focuses the element `selector` finds in the block, once the page has drawn the change.
fn focus_later(root: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || focus_in(root, selector));
}

fn open_in_new_tab() {
    let window = window();
    let Ok(base) = window.location().href() else {
        return;
    };
    let Ok(address) = Url::new_with_base(PAGE.href, &base) else {
        return;
    };
    let href = address.href();
    let _ = window.open_with_url_and_target_and_features(&href, "_blank", "noopener,noreferrer");
}

/// Closes the sheet once the block is wide enough for the sidebar. Dropping it stops watching.
struct SheetWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn Fn(Array)>,
}

impl SheetWatch {
    fn start(root: &Element, is_sheet_open: RwSignal<bool>) -> Option<Self> {
        let measured = root.clone();
        let on_resize = Closure::<dyn Fn(Array)>::new(move |_entries: Array| {
            let is_wide = measured.client_width() >= SIDEBAR_FROM_PX;
            if is_wide {
                is_sheet_open.try_set(false);
            }
        });
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(root);
        let watch = Self {
            observer,
            _on_resize: on_resize,
        };
        Some(watch)
    }
}

impl Drop for SheetWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// A section of the page under its heading, which the contents and the demonstration scroll to.
#[component]
fn Section(heading_id: &'static str, base_id: String, children: Children) -> impl IntoView {
    let id = heading_id_of(&base_id, heading_id);
    let title = title_of_heading(heading_id);
    let class = cn(&[HEADING, FOCUS_RING]);
    view! {
        <section class="flex flex-col gap-4">
            <h2 id=id data-heading=heading_id tabindex="-1" class=class>
                {title}
            </h2>
            {children()}
        </section>
    }
}

fn requirement_of(line: &'static str) -> impl IntoView {
    view! {
        <li class="flex items-baseline gap-3">
            <span
                aria-hidden="true"
                class="bg-foreground/30 size-1.5 shrink-0 translate-y-[-0.15em] rounded-full"
            ></span>
            {line}
        </li>
    }
}

fn next_step_of(step: &'static NavItem) -> impl IntoView {
    let class = cn(&[NEXT_STEP, FOCUS_RING]);
    view! {
        <li>
            <a href=step.href class=class>
                {step.title}
                <ArrowRightIcon class="size-4 transition-transform duration-100 group-hover:translate-x-0.5" />
            </a>
        </li>
    }
}

/// An installation page of product docs: a sidebar to search the pages, a sheet that holds it on
/// narrow screens, commands for each package manager, a page to copy as text or Markdown, and
/// contents that follow the heading being read.
#[component]
pub fn Docs01() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let node_ref = session.node_ref;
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
    let pending_frame = StoredValue::new(None::<AnimationFrameRequestHandle>);
    let sheet_watch = StoredValue::new_local(None::<SheetWatch>);
    let active_id = RwSignal::new(FIRST_HEADING);
    let is_sheet_open = RwSignal::new(false);
    let command_timer = use_timeouts();
    let page_timer = use_timeouts();
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        spoken_unless(is_autoplaying.get(), &spoken).to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let read_request = Memo::new(move |_| state.with(|state| state.read_request));
    let read_to = Memo::new(move |_| state.with(|state| state.read_to));
    let manager = Memo::new(move |_| state.with(|state| state.manager));
    let install_tab = Memo::new(move |_| state.with(|state| state.install_tab));
    let is_command_copied = Memo::new(move |_| state.with(|state| state.is_command_copied));
    let is_page_copied = Memo::new(move |_| state.with(|state| state.is_page_copied));
    let nav_query = Signal::derive(move || state.with(|state| state.nav_query.clone()));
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
    // Once the docs are wide enough for the sidebar, the sheet has nothing left to hold.
    Effect::new(move |_| {
        let is_open = is_sheet_open.get();
        let found = node_ref.get();
        // Clearing the watch drops it, which stops it.
        sheet_watch.set_value(None);
        if !is_open {
            return;
        }
        let Some(root) = found else {
            return;
        };
        let started = SheetWatch::start(&root, is_sheet_open);
        sheet_watch.set_value(started);
    });
    Effect::new(move |_| {
        let is_copied = is_command_copied.get();
        command_timer.clear_all();
        if !is_copied {
            return;
        }
        command_timer.schedule(move || act.run(DocsAction::CommandReset), COPIED_FOR_MS);
    });
    Effect::new(move |_| {
        let is_copied = is_page_copied.get();
        page_timer.clear_all();
        if !is_copied {
            return;
        }
        page_timer.schedule(move || act.run(DocsAction::PageReset), COPIED_FOR_MS);
    });
    on_cleanup(move || {
        let handle = pending_frame.try_get_value().flatten();
        if let Some(handle) = handle {
            handle.cancel();
        }
        let stopped = sheet_watch.try_update_value(Option::take);
        drop(stopped);
    });
    let measure_reading = move || {
        pending_frame.set_value(None);
        let Some(frame) = frame_ref.get_untracked() else {
            return;
        };
        let read_id = read_heading_of(&frame);
        let is_new = active_id.get_untracked() != read_id;
        if is_new {
            active_id.set(read_id);
        }
    };
    // The rail follows the scroll at most once a frame.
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
    // The sheet leaves the focus to whoever opened it: a person who did lands on its search.
    let open_sheet = move |_: ev::MouseEvent| {
        is_sheet_open.set(true);
        focus_later(node_ref, "[data-sheet-nav] input");
    };
    let close_sheet = Callback::new(move |()| {
        is_sheet_open.set(false);
        focus_later(node_ref, "[data-sheet-trigger]");
    });
    // A jump also hands the focus to the heading, so the keyboard reads on from there.
    let jump_to = Callback::new(move |heading_id: &'static str| {
        let Some(frame) = frame_ref.get_untracked() else {
            return;
        };
        let should_reduce = should_reduce_motion.get_untracked();
        let heading = scroll_frame_to(&frame, heading_id, should_reduce);
        if let Some(heading) = heading {
            focus_without_scrolling(&heading);
        }
    });
    let copy_command = Callback::new(move |()| {
        let command = init_command_of(manager.get_untracked());
        spawn_local(async move {
            let is_copied = write_text(&command).await;
            if !is_copied {
                return;
            }
            act.try_run(DocsAction::CommandCopied);
        });
    });
    let copy_page = Callback::new(move |format: TextFormat| {
        let text = page_text_of(manager.get_untracked(), format);
        spawn_local(async move {
            let is_copied = write_text(&text).await;
            if !is_copied {
                return;
            }
            act.try_run(DocsAction::PageCopied { format });
        });
    });
    let open_page = Callback::new(move |()| open_in_new_tab());
    let replay = Callback::new(move |()| {
        if let Some(frame) = frame_ref.get_untracked() {
            frame.set_scroll_top(0);
        }
        restart.run(());
    });
    let search = Callback::new(move |query: String| act.run(DocsAction::NavSearched { query }));
    let pick_manager =
        Callback::new(move |manager: Manager| act.run(DocsAction::ManagerPicked { manager }));
    let pick_tab = Callback::new(move |tab: InstallTab| act.run(DocsAction::TabPicked { tab }));
    let home_class = cn(&[HOME_LINK, FOCUS_RING]);
    let previous_class = cn(&[CARD, NEIGHBOUR, FOCUS_RING]);
    let next_class = cn(&[CARD, NEIGHBOUR, NEXT_END, FOCUS_RING]);
    let requirements = REQUIREMENTS.iter().copied().map(requirement_of);
    let requirements = requirements.collect_view();
    let next_steps = NEXT_STEPS.iter().map(next_step_of);
    let next_steps = next_steps.collect_view();
    // Parts as `AnyView`, so the page's view type stays shallow enough to compile.
    let top_bar = view! {
        <header
            inert=move || is_sheet_open.get()
            class="hairline-b border-border flex h-14 shrink-0 items-center gap-3 px-4 @2xl:px-6"
        >
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                attr:aria-label="Open the docs menu"
                attr:data-sheet-trigger="true"
                on_click=open_sheet
                class="text-muted-foreground -ms-1.5 @3xl:hidden"
            >
                <MenuIcon />
            </Button>
            <a href=DOCS.home_href class=home_class>
                <CompanyMark seed=DOCS.product.to_string() size=CompanyMarkSize::Lg />
                {DOCS.product}
                <span class="text-muted-foreground font-normal">"Docs"</span>
            </a>
            <Badge variant=BadgeVariant::Secondary class="tabular-nums">
                {DOCS.version}
            </Badge>
            <span class="flex-1"></span>
            <ReplayButton is_shown=can_replay on_replay=replay label="Replay" />
        </header>
    }
    .into_any();
    let page_header = view! {
        <header class="flex flex-col gap-4">
            <Breadcrumb>
                <BreadcrumbList>
                    <BreadcrumbItem>
                        <BreadcrumbLink href=DOCS.home_href>"Docs"</BreadcrumbLink>
                    </BreadcrumbItem>
                    <BreadcrumbSeparator />
                    <BreadcrumbItem>
                        <BreadcrumbLink href=DOCS.section_href>{PAGE.section}</BreadcrumbLink>
                    </BreadcrumbItem>
                    <BreadcrumbSeparator />
                    <BreadcrumbItem>
                        <BreadcrumbPage>{PAGE.title}</BreadcrumbPage>
                    </BreadcrumbItem>
                </BreadcrumbList>
            </Breadcrumb>
            <div class="flex flex-wrap items-center justify-between gap-3">
                <h1 class="text-2xl font-semibold text-balance @sm:text-3xl">{PAGE.title}</h1>
                <CopyPage is_copied=is_page_copied on_copy=copy_page on_open_in_new_tab=open_page />
            </div>
            <p class="text-muted-foreground text-base leading-7 text-pretty">{PAGE.lead}</p>
        </header>
    }
    .into_any();
    let sections = view! {
        <Section heading_id="requirements" base_id=base_id.clone()>
            <ul class="flex flex-col gap-2 text-[15px] leading-6">{requirements}</ul>
        </Section>
        <Section heading_id="install" base_id=base_id.clone()>
            <Install
                manager=manager
                tab=install_tab
                is_command_copied=is_command_copied
                pressed=pressed
                on_pick_manager=pick_manager
                on_pick_tab=pick_tab
                on_copy_command=copy_command
            />
        </Section>
        <Section heading_id="keys" base_id=base_id.clone()>
            <p class="text-[15px] leading-7 text-pretty">{KEYS_TEXT}</p>
            <CodeLine code=KEY_CODE />
            <p class="bg-warning/10 flex items-start gap-3 rounded-xl px-4 py-3 text-[13px] leading-5">
                <TriangleAlertIcon class="text-warning-foreground mt-px size-4 shrink-0" />
                <span>{KEYS_WARNING}</span>
            </p>
        </Section>
        <Section heading_id="check" base_id=base_id.clone()>
            <p class="text-[15px] leading-7 text-pretty">{CHECK_TEXT}</p>
            <CodeLine code=CHECK_CODE />
        </Section>
        <Section heading_id="next" base_id=base_id.clone()>
            <ul class="flex flex-col">{next_steps}</ul>
        </Section>
    }
    .into_any();
    let neighbours = view! {
        <nav aria-label="Previous and next pages" class="grid gap-3 @lg:grid-cols-2">
            <a href=PREVIOUS.href class=previous_class>
                <span class="text-muted-foreground flex items-center gap-1 text-xs">
                    <ArrowLeftIcon class="size-3.5 transition-transform duration-100 group-hover:-translate-x-0.5" />
                    "Previous"
                </span>
                <span class="text-sm font-medium">{PREVIOUS.title}</span>
            </a>
            <a href=NEXT.href class=next_class>
                <span class="text-muted-foreground flex items-center gap-1 text-xs">
                    "Next"
                    <ArrowRightIcon class="size-3.5 transition-transform duration-100 group-hover:translate-x-0.5" />
                </span>
                <span class="text-sm font-medium">{NEXT.title}</span>
            </a>
        </nav>
    }
    .into_any();
    let body = view! {
        <div inert=move || is_sheet_open.get() class="flex min-h-0 flex-1">
            <aside class="hairline-r border-border hidden w-64 shrink-0 overflow-y-auto p-4 @3xl:block">
                <DocsNav query=nav_query pressed=pressed on_search=search />
            </aside>
            <div
                node_ref=frame_ref
                on:scroll=follow_reading
                on:wheel=yield_to_wheel
                class="relative min-h-0 flex-1 overflow-y-auto overscroll-contain"
            >
                <div class="mx-auto grid max-w-5xl gap-10 px-4 py-8 @2xl:px-8 @5xl:grid-cols-[minmax(0,1fr)_11rem]">
                    <article class="flex min-w-0 flex-col gap-10">
                        {page_header}
                        {sections}
                        {neighbours}
                    </article>
                    <aside class="hidden @5xl:block">
                        <div class="sticky top-6">
                            <OnThisPage active_id=active_id base_id=base_id on_jump=jump_to />
                        </div>
                    </aside>
                </div>
            </div>
        </div>
    }
    .into_any();
    view! {
        <div
            node_ref=node_ref
            class="bg-background text-foreground @container relative flex h-dvh min-h-[36rem] w-full flex-col overflow-hidden"
        >
            {top_bar}
            {body}
            <InlineSheet
                side=InlineSheetSide::Start
                is_open=is_sheet_open
                on_close=close_sheet
                label="Docs"
                close_label="Close the docs menu"
                class="z-40 @3xl:hidden"
                panel_class="gap-2 overflow-y-auto p-3"
            >
                <div data-sheet-nav="true" class="px-1 pb-2">
                    <DocsNav query=nav_query pressed=pressed on_search=search on_pick=close_sheet />
                </div>
            </InlineSheet>
            <LiveRegion message=message />
        </div>
    }
}
