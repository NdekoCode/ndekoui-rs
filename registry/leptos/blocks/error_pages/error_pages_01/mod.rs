pub mod data;
pub mod matching;
pub mod page_search;
pub mod session;
pub mod trail_map;

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowRightIcon, IconProps};
use ndekoui_leptos::{cn, use_id};

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{POPULAR, PopularPage, SITE};
use self::matching::words_of;
use self::page_search::PageSearch;
use self::session::{
    LOOP_AFTER_MS, SearchAction, SearchState, initial, reducer, resting, script, suggestions_in,
};
use self::trail_map::TrailMap;

const HOME_LINK: &str = "flex items-center gap-2 rounded-md text-sm font-semibold";

const POPULAR_LINK: &str = "group hover:bg-foreground/[0.04] flex items-center gap-3 rounded-xl p-2 transition-colors duration-100";

fn match_line_of(state: &SearchState, count: usize) -> String {
    let words = words_of(&state.query);
    let has_words = !words.is_empty();
    let is_listed = state.is_open && has_words;
    if !is_listed {
        return String::new();
    }
    if count == 0 {
        return "No page matches".to_string();
    }
    if count == 1 {
        return "1 suggestion".to_string();
    }
    format!("{count} suggestions")
}

fn popular_row_of(page: &'static PopularPage) -> impl IntoView + use<> {
    let link_class = cn(&[POPULAR_LINK, FOCUS_RING]);
    let glyph_props = IconProps::builder()
        .class("text-muted-foreground size-4")
        .build();
    let glyph = (page.icon)(glyph_props);
    view! {
        <li>
            <a href=page.href class=link_class>
                <span class="keycap-3d flex size-8 shrink-0 items-center justify-center rounded-lg">
                    {glyph}
                </span>
                <span class="flex min-w-0 flex-col">
                    <span class="text-[13px] font-medium">{page.title}</span>
                    <span class="text-muted-foreground truncate text-xs">{page.lead}</span>
                </span>
                <ArrowRightIcon class="text-muted-foreground ms-auto size-4 shrink-0 transition-transform duration-100 group-hover:translate-x-0.5" />
            </a>
        </li>
    }
}

/// A calm 404 with a search that suggests pages as you type, popular pages and Go home: on the
/// folded map above, the trail that stops at the fold draws itself on to a pin once a page
/// matches.
#[component]
pub fn ErrorPages01() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let act = session.act;
    let popular_id = use_id();
    let popular_label = popular_id.clone();
    let suggestions = Memo::new(move |_| state.with(suggestions_in));
    let is_found = Signal::derive(move || suggestions.with(|pages| !pages.is_empty()));
    let message = Signal::derive(move || {
        let count = suggestions.with(Vec::len);
        let match_line = state.with(|state| match_line_of(state, count));
        spoken_unless(is_autoplaying.get(), &match_line).to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let query = Signal::derive(move || state.with(|state| state.query.clone()));
    let is_open = Signal::derive(move || state.with(|state| state.is_open));
    let active_index = Signal::derive(move || state.with(|state| state.active_index));
    let home_class = cn(&[HOME_LINK, FOCUS_RING]);
    let popular_rows = POPULAR.iter().map(popular_row_of).collect_view();
    // Parts as `AnyView`, so the page's view type stays shallow enough to compile.
    let header = view! {
        <header class="flex min-h-16 items-center gap-3 px-4 @2xl:px-8">
            <a href=SITE.home_href class=home_class>
                <CompanyMark seed=SITE.name.to_string() size=CompanyMarkSize::Lg />
                {SITE.name}
            </a>
            <span class="flex-1"></span>
            <ReplayButton is_shown=can_replay on_replay=session.restart label="Replay" />
        </header>
    }
    .into_any();
    let intro = view! {
        <div class="flex flex-col items-center gap-3 text-center">
            <p class="text-muted-foreground text-xs tabular-nums">"Error 404"</p>
            <h1 class="text-2xl font-semibold text-balance @sm:text-3xl">
                "Page not found"
            </h1>
            <p class="text-muted-foreground max-w-md text-sm text-pretty">
                "The link may be old, or the guide moved when we grouped the routes by region. Search for it, or start from a popular page."
            </p>
            <p class="text-muted-foreground font-mono text-xs break-all">
                {SITE.missing_address}
            </p>
        </div>
    }
    .into_any();
    let popular = view! {
        <section aria-labelledby=popular_label class="flex w-full flex-col gap-2">
            <h2 id=popular_id class="px-2 text-[13px] font-medium">
                "Popular pages"
            </h2>
            <ul class="bg-foreground/[0.025] grid gap-1 rounded-2xl p-1.5 @md:grid-cols-2">
                {popular_rows}
            </ul>
        </section>
    }
    .into_any();
    let trail = view! { <TrailMap is_found=is_found /> }.into_any();
    let search = view! {
        <PageSearch
            query=query
            is_open=is_open
            active_index=active_index
            suggestions=suggestions
            pressed=session.pressed
            is_demonstrating=is_autoplaying
            on_type=move |value: String| act.run(SearchAction::Typed { value })
            on_focus=move |()| act.run(SearchAction::Focused)
            on_move=move |by: i32| act.run(SearchAction::Moved { by })
            on_escape=move |()| act.run(SearchAction::Escaped)
            on_close=move |()| act.run(SearchAction::Closed)
        />
    }
    .into_any();
    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=session.node_ref
                class="bg-background text-foreground @container flex min-h-dvh w-full flex-col"
            >
                {header}
                <main class="flex flex-1 flex-col items-center px-4 pt-4 pb-16 @2xl:pt-8">
                    <div class="flex w-full max-w-xl flex-col items-center gap-8">
                        {trail}
                        {intro}
                        {search}
                        {popular}
                        <Button size=ButtonSize::Lg href=SITE.home_href>
                            "Go home"
                        </Button>
                    </div>
                </main>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
