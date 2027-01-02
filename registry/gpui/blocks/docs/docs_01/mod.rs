pub mod copy_page;
pub mod data;
pub mod docs_nav;
pub mod install;
pub mod matching;
pub mod on_this_page;
pub mod page_text;
pub mod session;

use gpui::{ClickEvent, Role, ScrollEvent};
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::icons::{ArrowLeftIcon, ArrowRightIcon, MenuIcon, TriangleAlertIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::wait_ms;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::focus_ring;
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

const COPIED_FOR_MS: u64 = 1600;

const FIRST_HEADING: &str = HEADINGS[0].id;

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

fn next_step_look() -> Look {
    Look::new()
        .group("group")
        .text_color(theme().primary_ink)
        .flex()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_sm)
        .py_1()
        .text_size(px(15.0))
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline())
}

fn heading_look() -> Look {
    Look::new()
        .rounded(theme().radius_sm)
        .text_xl()
        .line_height(rems(1.75))
        .font_weight(FontWeight::SEMIBOLD)
        .balance()
}

fn home_link_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .text_sm()
        .line_height(rems(1.25))
        .font_weight(FontWeight::SEMIBOLD)
}

fn heading_id_of(base_id: &str, heading_id: &str) -> String {
    format!("{base_id}-{heading_id}")
}

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

fn target_of(heading_id: &'static str) -> Option<&'static str> {
    if heading_id == TOP {
        return None;
    }
    Some(heading_id)
}

fn title_of_heading(heading_id: &str) -> &'static str {
    let heading = HEADINGS.iter().find(|candidate| candidate.id == heading_id);
    let Some(heading) = heading else {
        return "";
    };
    heading.title
}

fn scroll_frame_to(heading_id: Option<&'static str>, behavior: &'static str, should_focus: bool) {
    scroll_frame_script(heading_id, behavior, should_focus);
}

fn focus_later(selector: &'static str) {
    page::focus_on(selector);
}

fn open_in_new_tab() {
    open_in_new_tab_script(PAGE.href);
}

async fn name_read_heading(script: Script, active_id: Signal<&'static str>) {
    loop {
        let received = script.recv::<usize>().await;
        let Ok(index) = received else {
            return;
        };
        let Some(heading) = HEADINGS.get(index) else {
            continue;
        };
        active_id.set(heading.id);
    }
}

fn follow_reading(active_id: Signal<&'static str>) -> Script {
    let running = follow_reading_script();
    spawn(name_read_heading(running, active_id));
    running
}

async fn close_when_wide(script: Script, is_sheet_open: Signal<bool>) {
    loop {
        let received = script.recv::<bool>().await;
        if received.is_err() {
            return;
        }
        is_sheet_open.set(false);
    }
}

fn watch_width(is_sheet_open: Signal<bool>) -> Script {
    let running = watch_width_script();
    spawn(close_when_wide(running, is_sheet_open));
    running
}

fn stop_script(script: CopyValue<Option<Script>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

struct Section {
    key: Key,
    heading_id: &'static str,
    base_id: String,
    children: Vec<AnyElement>,
}

component!(Section);

impl Section {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            heading_id: "",
            base_id: String::new(),
            children: Vec::new(),
        }
    }

    pub fn heading_id(mut self, heading_id: &'static str) -> Self {
        self.heading_id = heading_id;
        self
    }

    pub fn base_id(mut self, base_id: impl Into<String>) -> Self {
        self.base_id = base_id.into();
        self
    }
}

impl ParentElement for Section {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Section {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            heading_id,
            base_id,
            children,
            ..
        } = self;

        let id = heading_id_of(&base_id, heading_id);
        let title = title_of_heading(heading_id);
        let look = cn([heading_look(), focus_ring()]);
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                html::tag()
                    .look(look)
                    .id(id)
                    .data(format!("heading={heading_id}"), true)
                    .tabindex(-1)
                    .child(title),
            )
            .children(children)
    }
}

fn requirement_of(line: &'static str) -> AnyElement {
    div()
        .id(line)
        .look(Look::new().flex().items_baseline().gap_3())
        .child(
            div()
                .look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.3))
                        .size_1p5()
                        .flex_shrink_0()
                        .using(|look, vars| look.translate_y(vars.em(-0.15)))
                        .rounded_full(),
                )
                .data("aria-hidden", true),
        )
        .child(line)
        .into_any_element()
}

fn next_step_of(step: &'static NavItem) -> AnyElement {
    let look = cn([next_step_look(), focus_ring()]);
    div()
        .id(step.id)
        .child(
            html::anchor()
                .look(look)
                .href(step.href)
                .child(step.title)
                .child(
                    ArrowRightIcon::new().look(
                        Look::new()
                            .size_4()
                            .transition(Moves::MOVE, 100, Curve::Default)
                            .group_hover("group", |look| look.translate_x(rems(0.125))),
                    ),
                ),
        )
        .into_any_element()
}

pub struct Docs01 {
    key: Key,
}

component!(Docs01);
ndekoui_gpui::default_new!(Docs01);

#[allow(dead_code)]
impl Docs01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Docs01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let base_id = use_id(window, cx);
        let active_id = use_signal(window, cx, || FIRST_HEADING);
        let is_sheet_open = use_signal(window, cx, || false);
        let reading = use_hook(window, cx, || CopyValue::new(None::<Script>));
        let width_watch = use_hook(window, cx, || CopyValue::new(None::<Script>));
        let command_timer = use_timeouts(window, cx);
        let page_timer = use_timeouts(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let should_reduce = should_reduce_motion();
        let is_open = is_sheet_open();
        let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        use_effect(window, cx, {
            let active_id = active_id.clone();
            let reading = reading.clone();
            move || {
                stop_script(reading);
                let running = follow_reading(active_id);
                reading.set(Some(running));
            }
        });
        use_reactive_effect(window, cx, (is_open,), {
            let is_sheet_open = is_sheet_open.clone();
            let width_watch = width_watch.clone();
            move |(is_open,)| {
                stop_script(width_watch);
                if !is_open {
                    return;
                }
                let running = watch_width(is_sheet_open);
                width_watch.set(Some(running));
            }
        });
        use_drop(window, cx, move || {
            stop_script(reading);
            stop_script(width_watch);
        });
        use_reactive_effect(
            window,
            cx,
            (state.read_request, state.read_to, should_reduce),
            move |(request, heading, should_reduce)| {
                if request == 0 {
                    return;
                }
                let target = target_of(heading);
                let behavior = scroll_behavior_of(should_reduce);
                scroll_frame_to(target, behavior, false);
            },
        );
        use_reactive_effect(window, cx, (state.is_command_copied,), {
            let session = session.clone();
            move |(is_copied,)| {
                command_timer.clear_all();
                if !is_copied {
                    return;
                }
                command_timer.schedule(
                    {
                        let session = session.clone();
                        move || session.act(DocsAction::CommandReset)
                    },
                    COPIED_FOR_MS,
                );
            }
        });
        use_reactive_effect(window, cx, (state.is_page_copied,), {
            let session = session.clone();
            move |(is_copied,)| {
                page_timer.clear_all();
                if !is_copied {
                    return;
                }
                page_timer.schedule(
                    {
                        let session = session.clone();
                        move || session.act(DocsAction::PageReset)
                    },
                    COPIED_FOR_MS,
                );
            }
        });
        let yield_to_wheel = {
            let session = session.clone();
            move |_: ScrollEvent| {
                if session.is_autoplaying() {
                    session.take_over();
                }
            }
        };
        let open_sheet = {
            let is_sheet_open = is_sheet_open.clone();
            move |_: ClickEvent| {
                is_sheet_open.set(true);
                focus_later("[data-docs-search]");
            }
        };
        let close_sheet = use_callback(window, cx, move |()| {
            is_sheet_open.set(false);
            focus_later("[data-sheet-trigger]");
        });
        let jump_to = move |heading_id: &'static str| {
            let behavior = scroll_behavior_of(should_reduce_motion());
            scroll_frame_to(Some(heading_id), behavior, true);
        };
        let copy_command = {
            let session = session.clone();
            move |()| {
                let manager = session.state().manager;
                let command = init_command_of(manager);
                spawn({
                    let session = session.clone();
                    async move {
                        let is_copied = write_text(command).await;
                        if !is_copied {
                            return;
                        }
                        session.act(DocsAction::CommandCopied);
                    }
                });
            }
        };
        let copy_page = {
            let session = session.clone();
            move |format: TextFormat| {
                let manager = session.state().manager;
                let text = page_text_of(manager, format);
                spawn({
                    let session = session.clone();
                    async move {
                        let is_copied = write_text(text).await;
                        if !is_copied {
                            return;
                        }
                        session.act(DocsAction::PageCopied { format });
                    }
                });
            }
        };
        let open_page = move |()| open_in_new_tab();
        let replay = {
            let session = session.clone();
            move |()| {
                scroll_frame_to(None, "auto", false);
                session.restart();
            }
        };
        let search = {
            let session = session.clone();
            move |query: String| session.act(DocsAction::NavSearched { query })
        };
        let pick_manager = {
            let session = session.clone();
            move |manager: Manager| session.act(DocsAction::ManagerPicked { manager })
        };
        let pick_tab = {
            let session = session.clone();
            move |tab: InstallTab| session.act(DocsAction::TabPicked { tab })
        };
        let home_look = cn([home_link_look(), focus_ring()]);
        let own_previous_look = cn([card_look(), neighbour_look(), focus_ring()]);
        let own_next_look = cn([card_look(), neighbour_look(), next_end_look(), focus_ring()]);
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
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .h(rems(3.5))
                            .flex_shrink_0()
                            .items_center()
                            .gap_3()
                            .px_4()
                            .at_container(px(672.0), |look| look.px_6()),
                    )
                    .inert(is_open)
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .ml_neg_1p5()
                                    .at_container(px(768.0), |look| look.hidden()),
                            )
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label("Open the docs menu")
                            .data("sheet-trigger", true)
                            .on_click(open_sheet)
                            .child(MenuIcon::new()),
                    )
                    .child(
                        html::anchor()
                            .look(home_look)
                            .href(DOCS.home_href)
                            .child(
                                CompanyMark::new()
                                    .seed(DOCS.product)
                                    .size(CompanyMarkSize::Lg),
                            )
                            .child(DOCS.product)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .font_weight(FontWeight::NORMAL),
                                    )
                                    .child("Docs"),
                            ),
                    )
                    .child(
                        Badge::new()
                            .look(Look::new().tabular())
                            .variant(BadgeVariant::Secondary)
                            .child(DOCS.version),
                    )
                    .child(div().look(Look::new().flex_1()))
                    .child(
                        ReplayButton::new()
                            .is_shown(can_replay)
                            .on_replay(replay)
                            .label("Replay"),
                    ),
            )
            .child(
                html::tag()
                    .look(Look::new().flex().min_h_0().flex_1())
                    .inert(is_open)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hairline_r()
                                    .border_color(theme().border)
                                    .hidden()
                                    .w_64()
                                    .flex_shrink_0()
                                    .overflow_y_scroll()
                                    .p_4()
                                    .at_container(px(768.0), |look| look.block()),
                            )
                            .role(Role::Complementary)
                            .child(
                                DocsNav::new()
                                    .query(state.nav_query.clone())
                                    .when_some(
                                        pressed,
                                        |parent, pressed| parent.pressed(pressed),
                                    )
                                    .on_search(search),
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
                            .on_wheel(yield_to_wheel)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mx_auto()
                                            .grid()
                                            .grid_cols(1)
                                            .max_w(rems(64.0))
                                            .gap_10()
                                            .px_4()
                                            .py_8()
                                            .at_container(px(672.0), |look| look.px_8())
                                            .at_container(
                                                px(1024.0),
                                                |look| {
                                                    look.grid_columns(&[Track::Fr(1.0), Track::Rem(11.0)])
                                                },
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_w_0().flex_col().gap_10())
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_4())
                                                    .child(
                                                        Breadcrumb::new()
                                                            .child(
                                                                BreadcrumbList::new()
                                                                    .child(
                                                                        BreadcrumbItem::new()
                                                                            .child(
                                                                                BreadcrumbLink::new().href(DOCS.home_href).child("Docs"),
                                                                            ),
                                                                    )
                                                                    .child(BreadcrumbSeparator::new())
                                                                    .child(
                                                                        BreadcrumbItem::new()
                                                                            .child(
                                                                                BreadcrumbLink::new()
                                                                                    .href(DOCS.section_href)
                                                                                    .child(PAGE.section),
                                                                            ),
                                                                    )
                                                                    .child(BreadcrumbSeparator::new())
                                                                    .child(
                                                                        BreadcrumbItem::new()
                                                                            .child(BreadcrumbPage::new().child(PAGE.title)),
                                                                    ),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .flex()
                                                                    .flex_wrap()
                                                                    .items_center()
                                                                    .justify_between()
                                                                    .gap_3(),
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
                                                                    .child(PAGE.title),
                                                            )
                                                            .child(
                                                                CopyPage::new()
                                                                    .is_copied(state.is_page_copied)
                                                                    .on_copy(copy_page)
                                                                    .on_open_in_new_tab(open_page),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_base()
                                                                    .line_height(rems(1.75)),
                                                            )
                                                            .child(PAGE.lead),
                                                    ),
                                            )
                                            .child(
                                                Section::new()
                                                    .heading_id("requirements")
                                                    .base_id(base_id.clone())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .flex()
                                                                    .flex_col()
                                                                    .gap_2()
                                                                    .text_size(px(15.0))
                                                                    .line_height(rems(1.5)),
                                                            )
                                                            .role(Role::List)
                                                            .children(
                                                                REQUIREMENTS.iter().map(|line| requirement_of(line)),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                Section::new()
                                                    .heading_id("install")
                                                    .base_id(base_id.clone())
                                                    .child(
                                                        Install::new(state.manager, state.install_tab)
                                                            .is_command_copied(state.is_command_copied)
                                                            .when_some(
                                                                pressed,
                                                                |parent, pressed| parent.pressed(pressed),
                                                            )
                                                            .on_pick_manager(pick_manager)
                                                            .on_pick_tab(pick_tab)
                                                            .on_copy_command(copy_command),
                                                    ),
                                            )
                                            .child(
                                                Section::new()
                                                    .heading_id("keys")
                                                    .base_id(base_id.clone())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new().text_size(px(15.0)).line_height(rems(1.75)),
                                                            )
                                                            .child(KEYS_TEXT),
                                                    )
                                                    .child(CodeLine::new().code(KEY_CODE))
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .bg(theme().warning.opacity(0.1))
                                                                    .flex()
                                                                    .items_start()
                                                                    .gap_3()
                                                                    .rounded(theme().radius_xl)
                                                                    .px_4()
                                                                    .py_3()
                                                                    .text_size(px(13.0))
                                                                    .line_height(rems(1.25)),
                                                            )
                                                            .child(
                                                                TriangleAlertIcon::new()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().warning_foreground)
                                                                            .mt_px()
                                                                            .size_4()
                                                                            .flex_shrink_0(),
                                                                    ),
                                                            )
                                                            .child(div().look(Look::new()).child(KEYS_WARNING)),
                                                    ),
                                            )
                                            .child(
                                                Section::new()
                                                    .heading_id("check")
                                                    .base_id(base_id.clone())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new().text_size(px(15.0)).line_height(rems(1.75)),
                                                            )
                                                            .child(CHECK_TEXT),
                                                    )
                                                    .child(CodeLine::new().code(CHECK_CODE)),
                                            )
                                            .child(
                                                Section::new()
                                                    .heading_id("next")
                                                    .base_id(base_id.clone())
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().flex_col())
                                                            .role(Role::List)
                                                            .children(NEXT_STEPS.iter().map(|step| next_step_of(step))),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .grid()
                                                            .gap_3()
                                                            .at_container(px(512.0), |look| look.grid_cols(2)),
                                                    )
                                                    .role(Role::Navigation)
                                                    .aria_label("Previous and next pages")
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
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .hidden()
                                                    .at_container(px(1024.0), |look| look.block()),
                                            )
                                            .role(Role::Complementary)
                                            .child(
                                                div()
                                                    .look(Look::new().sticky().top_6())
                                                    .child(
                                                        OnThisPage::new()
                                                            .active_id(active_id())
                                                            .base_id(base_id.clone())
                                                            .on_jump(jump_to),
                                                    ),
                                            ),
                                    ),
                            ),
                    ),
            )
            .child(
                InlineSheet::new()
                    .look(
                        Look::new().z(40).at_container(px(768.0), |look| look.hidden()),
                    )
                    .side(InlineSheetSide::Start)
                    .is_open(is_open)
                    .on_close({
                        let close_sheet = close_sheet.clone();
                        move |event| close_sheet.call(event)
                    })
                    .label("Docs")
                    .close_label("Close the docs menu")
                    .panel_look(Look::new().gap_2().overflow_y_scroll().p_3())
                    .child(
                        html::tag()
                            .look(Look::new().px_1().pb_2())
                            .data("sheet-nav", true)
                            .child(
                                DocsNav::new()
                                    .query(state.nav_query.clone())
                                    .when_some(
                                        pressed,
                                        |parent, pressed| parent.pressed(pressed),
                                    )
                                    .on_search(search)
                                    .on_pick(move |event| close_sheet.call(event)),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(session.probe())
    }
}

const READING_LINE_PX: f64 = 96.0;

fn follow_reading_script() -> Script {
    Script::run(|item| async move {
        let mut last = 0;
        while !item.has_heard() {
            let index = page::read_index("[data-heading]", READING_LINE_PX);
            if index != last {
                last = index;
                let _ = item.send(index);
            }
            wait_ms(100).await;
        }
    })
}

const HEADING_GAP_PX: f64 = 64.0;

fn scroll_frame_script(heading_id: Option<&'static str>, behavior: &str, takes_focus: bool) {
    let glides = behavior == "smooth";
    let Some(heading_id) = heading_id else {
        page::scroll_around_to("[data-heading]", 0.0, glides);
        return;
    };
    let heading = format!("[data-heading=\"{heading_id}\"]");
    page::start_on(&heading, HEADING_GAP_PX, glides);
    if takes_focus {
        page::focus_on(&heading);
    }
}

const WIDE_FROM_PX: f64 = 768.0;

fn watch_width_script() -> Script {
    Script::run(|item| async move {
        while !item.has_heard() {
            let is_wide = page::window_width() >= WIDE_FROM_PX;
            if is_wide {
                let _ = item.send(true);
                return;
            }
            wait_ms(150).await;
        }
    })
}

fn open_in_new_tab_script(href: &str) {
    page::open(href);
}
