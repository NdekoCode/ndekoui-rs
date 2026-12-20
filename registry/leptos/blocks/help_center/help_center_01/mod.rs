pub mod data;
pub mod help_search;
pub mod matching;
pub mod session;

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    CalendarCheckIcon, ChevronRightIcon, Icon, IconProps, ReceiptIcon, RocketIcon, ShieldCheckIcon,
    UsersIcon, WalletIcon,
};
use ndekoui_leptos::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::wash::Wash;

use self::data::{ARTICLES, Article, CATEGORIES, CONTACT, Category, CategoryId, POPULAR_IDS, SITE};
use self::help_search::{HelpSearch, category_title_of};
use self::matching::{count_in, matches_of, total_in, words_of};
use self::session::{
    HelpAction, HelpState, LOOP_AFTER_MS, initial, reducer, resting, script, suggestions_in,
};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const HERO: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] relative isolate z-10 flex flex-col items-center gap-4 rounded-2xl px-5 py-10 text-center shadow-[0_1px_2px_rgb(0_0_0/0.04)] @2xl:py-14";

const HOME_LINK: &str = "flex items-center gap-2 rounded-md text-sm font-semibold";

const CATEGORY_LINK: &str = "group hover:bg-foreground/[0.02] flex h-full items-start gap-3 p-4 transition-[opacity,background-color] duration-200";

const POPULAR_LINK: &str = "group hover:bg-foreground/[0.03] flex items-center gap-3 rounded-lg px-3 py-2.5 transition-colors duration-100";

const UNIT_LABELS: [&str; 3] = ["articles", "article", "matching"];

fn glyph_of(category: CategoryId) -> Icon {
    match category {
        CategoryId::Start => RocketIcon,
        CategoryId::Payroll => CalendarCheckIcon,
        CategoryId::People => UsersIcon,
        CategoryId::Taxes => ReceiptIcon,
        CategoryId::Payments => WalletIcon,
        CategoryId::Account => ShieldCheckIcon,
    }
}

fn is_popular(article: &&'static Article) -> bool {
    POPULAR_IDS.contains(&article.id)
}

fn unit_of(count: usize, is_searching: bool) -> &'static str {
    if is_searching {
        return "matching";
    }
    if count == 1 {
        return "article";
    }
    "articles"
}

fn unit_labels() -> Vec<String> {
    let labels = UNIT_LABELS.map(str::to_string);
    labels.to_vec()
}

fn none_look_of(has_none: bool) -> &'static str {
    if has_none {
        return "opacity-45";
    }
    ""
}

fn count_of(category: CategoryId, is_searching: bool, matches: &[&'static Article]) -> usize {
    if is_searching {
        return count_in(matches, category);
    }
    total_in(category)
}

fn match_line_of(state: &HelpState, count: usize) -> String {
    let words = words_of(&state.query);
    let has_words = !words.is_empty();
    let is_listed = state.is_open && has_words;
    if !is_listed {
        return String::new();
    }
    if count == 0 {
        return "No article matches".to_string();
    }
    if count == 1 {
        return "1 article matches".to_string();
    }
    format!("{count} articles match")
}

/// A topic with its articles counted: all of them, or the matching ones while a search runs.
#[component]
fn CategoryCard(
    category: &'static Category,
    #[prop(into)] count: Signal<usize>,
    #[prop(into)] is_searching: Signal<bool>,
) -> impl IntoView {
    let glyph_props = IconProps::builder()
        .class("text-muted-foreground size-4")
        .build();
    let icon = glyph_of(category.id);
    let glyph = icon(glyph_props);
    let class = move || {
        let has_none = is_searching.get() && count.get() == 0;
        let none_look = none_look_of(has_none);
        cn(&[CARD, CATEGORY_LINK, none_look, FOCUS_RING])
    };
    let value = Signal::derive(move || count.get() as f64);
    let unit = Signal::derive(move || unit_of(count.get(), is_searching.get()).to_string());
    let labels = Signal::derive(unit_labels);
    view! {
        <li>
            <a href=category.href class=class>
                <span class="keycap-3d flex size-9 shrink-0 items-center justify-center rounded-lg">
                    {glyph}
                </span>
                <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <span class="text-[13px] font-medium">{category.title}</span>
                    <span class="text-muted-foreground text-xs text-pretty">{category.lead}</span>
                </span>
                <span class="text-muted-foreground flex shrink-0 items-baseline gap-1 text-xs tabular-nums">
                    <MotionNumber value=value />
                    <WordRoll text=unit labels=labels />
                </span>
            </a>
        </li>
    }
}

fn popular_row_of(article: &'static Article) -> impl IntoView + use<> {
    let link_class = cn(&[POPULAR_LINK, FOCUS_RING]);
    view! {
        <li>
            <a href=article.href class=link_class>
                <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <span class="truncate text-[13px] font-medium">{article.title}</span>
                    <span class="text-muted-foreground text-xs">{category_title_of(article)}</span>
                </span>
                <ChevronRightIcon class="text-muted-foreground size-4 shrink-0 transition-transform duration-100 group-hover:translate-x-0.5" />
            </a>
        </li>
    }
}

/// A help center home: a search that suggests articles as you type while the topics below count
/// the matches, popular articles and a way to reach support.
#[component]
pub fn HelpCenter01() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let act = session.act;
    let topics_id = use_id();
    let topics_label = topics_id.clone();
    let popular_id = use_id();
    let popular_label = popular_id.clone();
    let matches = Memo::new(move |_| state.with(|state| matches_of(&state.query)));
    let suggestions = Memo::new(move |_| state.with(suggestions_in));
    let is_searching = Memo::new(move |_| {
        let words = state.with(|state| words_of(&state.query));
        !words.is_empty()
    });
    let match_count = Signal::derive(move || matches.with(Vec::len));
    let message = Signal::derive(move || {
        let count = match_count.get();
        let match_line = state.with(|state| match_line_of(state, count));
        spoken_unless(is_autoplaying.get(), &match_line).to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let query = Signal::derive(move || state.with(|state| state.query.clone()));
    let is_open = Signal::derive(move || state.with(|state| state.is_open));
    let active_index = Signal::derive(move || state.with(|state| state.active_index));
    let home_class = cn(&[HOME_LINK, FOCUS_RING]);
    let popular_class = cn(&[CARD, "flex flex-col p-1"]);
    let contact_class = cn(&[CARD, "flex flex-col gap-4 self-start p-5"]);
    let category_cards = CATEGORIES.iter().map(|category| {
        let count = Signal::derive(move || {
            let searching = is_searching.get();
            matches.with(|matches| count_of(category.id, searching, matches))
        });
        view! { <CategoryCard category=category count=count is_searching=is_searching /> }
    });
    let category_cards = category_cards.collect_view();
    let popular = ARTICLES.iter().filter(is_popular);
    let popular_rows = popular.map(popular_row_of);
    let popular_rows = popular_rows.collect_view();
    // Parts as `AnyView`, so the page's view type stays shallow enough to compile.
    let header = view! {
        <header class="flex min-h-8 items-center gap-2">
            <a href=SITE.home_href class=home_class>
                <CompanyMark seed=SITE.name.to_string() size=CompanyMarkSize::Lg />
                {SITE.name}
            </a>
            <span class="text-muted-foreground text-sm">"Help"</span>
            <span class="flex-1"></span>
            <ReplayButton is_shown=can_replay on_replay=session.restart label="Replay" />
        </header>
    }
    .into_any();
    let hero = view! {
        <section class=HERO>
            <Wash />
            <h1 class="text-2xl font-semibold text-balance @sm:text-3xl">"How can we help?"</h1>
            <p class="text-muted-foreground max-w-md text-sm text-pretty">
                "Search the guides, or start from a topic below."
            </p>
            <HelpSearch
                query=query
                is_open=is_open
                active_index=active_index
                suggestions=suggestions
                match_count=match_count
                pressed=session.pressed
                is_demonstrating=is_autoplaying
                on_type=move |value: String| act.run(HelpAction::Typed { value })
                on_focus=move |()| act.run(HelpAction::Focused)
                on_move=move |by: i32| act.run(HelpAction::Moved { by })
                on_escape=move |()| act.run(HelpAction::Escaped)
                on_close=move |()| act.run(HelpAction::Closed)
            />
        </section>
    }
    .into_any();
    let topics = view! {
        <section aria-labelledby=topics_label class="flex flex-col gap-3">
            <h2 id=topics_id class="px-1 text-[13px] font-medium">
                "Topics"
            </h2>
            <ul class="grid gap-3 @lg:grid-cols-2 @3xl:grid-cols-3">{category_cards}</ul>
        </section>
    }
    .into_any();
    let contact = view! {
        <section aria-label="Contact support" class=contact_class>
            <div class="flex items-center gap-3">
                <Avatar seed=CONTACT.person class="size-10" />
                <div class="flex min-w-0 flex-col">
                    <p class="text-sm font-medium">{CONTACT.person}</p>
                    <p class="text-muted-foreground text-xs">{CONTACT.role}</p>
                </div>
            </div>
            <div class="flex flex-col gap-1">
                <p class="text-[13px] font-medium">"Still stuck?"</p>
                <p class="text-muted-foreground text-[13px] text-pretty">{CONTACT.lead}</p>
                <p class="text-muted-foreground text-xs">{CONTACT.hours}</p>
            </div>
            <div class="flex flex-wrap gap-2">
                <Button href=CONTACT.chat_href>"Start a chat"</Button>
                <Button variant=ButtonVariant::Outline href=CONTACT.email_href>
                    "Email us"
                </Button>
            </div>
        </section>
    }
    .into_any();
    let lower = view! {
        <div class="grid gap-10 @3xl:grid-cols-[minmax(0,1fr)_20rem] @3xl:gap-8">
            <section aria-labelledby=popular_label class="flex flex-col gap-3">
                <h2 id=popular_id class="px-1 text-[13px] font-medium">
                    "Popular articles"
                </h2>
                <ul class=popular_class>{popular_rows}</ul>
            </section>
            {contact}
        </div>
    }
    .into_any();
    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=session.node_ref
                class="bg-background text-foreground @container min-h-dvh w-full"
            >
                <div class="mx-auto flex max-w-5xl flex-col gap-10 px-4 py-6 @2xl:px-8 @2xl:py-8">
                    {header}
                    {hero}
                    {topics}
                    {lower}
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
