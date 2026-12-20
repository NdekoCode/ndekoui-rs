pub mod data;
pub mod feedback_card;
pub mod session;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::{ChevronRightIcon, InfoIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{
    ARTICLE, ArticleBlock, ArticleSection, CONTACT, RELATED, RelatedArticle, SECTIONS, SITE,
};
use self::feedback_card::FeedbackCard;
use self::session::{Answer, FeedbackAction, LOOP_AFTER_MS, initial, reducer, resting, script};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const HOME_LINK: &str = "flex items-center gap-2 rounded-md text-sm font-semibold";

const NOTE_LINK: &str =
    "text-primary-ink rounded-sm font-medium underline-offset-4 hover:underline";

const RELATED_LINK: &str = "group hover:bg-foreground/[0.03] flex items-center gap-2 rounded-lg px-2 py-2 text-[13px] transition-colors duration-100";

const STEP_NUMBER: &str = "keycap-3d text-muted-foreground flex size-6 shrink-0 items-center justify-center rounded-md text-xs font-medium tabular-nums";

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let found = root.query_selector(selector);
    let Ok(Some(target)) = found else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

/// Focuses what `selector` finds in the block once the page has drawn it.
fn focus_later(root: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || focus_in(root, selector));
}

/// Where the focus goes after an answer: the controls a person used leave with the question.
fn follow_of(answer: Answer) -> &'static str {
    if answer == Answer::No {
        return "[data-reason]";
    }
    "[data-thanks]"
}

fn step_row_of(index: usize, item: &'static str) -> impl IntoView + use<> {
    let number = index + 1;
    view! {
        <li class="flex items-start gap-3">
            <span class=STEP_NUMBER>{number}</span>
            <span class="pt-0.5 text-[15px] leading-6 text-pretty">{item}</span>
        </li>
    }
}

fn block_of(block: &'static ArticleBlock) -> AnyView {
    match block {
        ArticleBlock::Steps { items } => {
            let rows = items.iter().enumerate();
            let rows = rows.map(|(index, item)| step_row_of(index, item));
            let rows = rows.collect_view();
            view! { <ol class="flex flex-col gap-3">{rows}</ol> }.into_any()
        }
        ArticleBlock::Note {
            text,
            link_label,
            href,
        } => {
            let link_class = cn(&[NOTE_LINK, FOCUS_RING]);
            view! {
                <p class="bg-info/10 flex items-start gap-3 rounded-xl px-4 py-3 text-[13px] leading-5">
                    <InfoIcon class="text-info-foreground mt-px size-4 shrink-0" />
                    <span>
                        {*text}
                        " "
                        <a href=*href class=link_class>
                            {*link_label}
                        </a>
                    </span>
                </p>
            }
            .into_any()
        }
        ArticleBlock::Paragraph { text } => {
            view! { <p class="text-[15px] leading-7 text-pretty">{*text}</p> }.into_any()
        }
    }
}

fn section_of(section: &'static ArticleSection) -> impl IntoView + use<> {
    let blocks = section.blocks.iter().map(block_of);
    let blocks = blocks.collect_view();
    view! {
        <section class="flex flex-col gap-4">
            <h2 class="text-lg font-semibold text-balance">{section.title}</h2>
            {blocks}
        </section>
    }
}

fn related_row_of(related: &'static RelatedArticle) -> impl IntoView + use<> {
    let link_class = cn(&[RELATED_LINK, FOCUS_RING]);
    view! {
        <li>
            <a href=related.href class=link_class>
                <span class="min-w-0 flex-1 text-pretty">{related.title}</span>
                <ChevronRightIcon class="text-muted-foreground size-4 shrink-0 transition-transform duration-100 group-hover:translate-x-0.5" />
            </a>
        </li>
    }
}

/// A help article with a short feedback question under it: Yes thanks the reader, No asks what was
/// missing and sends it to the people who write the articles.
#[component]
pub fn HelpCenter02() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let root = session.node_ref;
    let state = session.state;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let act = session.act;
    let related_id = use_id();
    let related_label = related_id.clone();
    use_kept_height(root);
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        spoken_unless(is_autoplaying.get(), &spoken).to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let act_and_follow = move |action: FeedbackAction, selector: &'static str| {
        act.run(action);
        focus_later(root, selector);
    };
    let answer = Callback::new(move |answer: Answer| {
        let selector = follow_of(answer);
        act_and_follow(FeedbackAction::Answered { answer }, selector);
    });
    let type_reason = Callback::new(move |value: String| act.run(FeedbackAction::Typed { value }));
    let send = Callback::new(move |()| act_and_follow(FeedbackAction::Sent, "[data-thanks]"));
    let skip = Callback::new(move |()| act_and_follow(FeedbackAction::Skipped, "[data-thanks]"));
    let change =
        Callback::new(move |()| act_and_follow(FeedbackAction::Changed, "[data-answer-yes]"));
    let home_class = cn(&[HOME_LINK, FOCUS_RING]);
    let contact_class = cn(&[CARD, "flex flex-col gap-4 p-5"]);
    let sections = SECTIONS.iter().map(section_of);
    let sections = sections.collect_view();
    let related_rows = RELATED.iter().map(related_row_of);
    let related_rows = related_rows.collect_view();
    let reading_line = format!("{} · {} min read", ARTICLE.updated, ARTICLE.minutes);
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
    let trail = view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink href=SITE.help_href>"Help center"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink href=SITE.topic_href>{ARTICLE.topic}</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem class="min-w-0">
                    <BreadcrumbPage class="truncate">{ARTICLE.title}</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
    .into_any();
    let article = view! {
        <div class="flex min-w-0 flex-col gap-10">
            <article class="flex flex-col gap-8">
                <header class="flex flex-col gap-3">
                    <h1 class="text-2xl font-semibold text-balance @sm:text-3xl">
                        {ARTICLE.title}
                    </h1>
                    <p class="text-muted-foreground text-xs tabular-nums">{reading_line}</p>
                    <p class="text-muted-foreground text-base leading-7 text-pretty">
                        {ARTICLE.lead}
                    </p>
                </header>
                {sections}
            </article>
            <FeedbackCard
                state=state
                pressed=session.pressed
                on_answer=answer
                on_type=type_reason
                on_send=send
                on_skip=skip
                on_change=change
            />
        </div>
    }
    .into_any();
    let aside = view! {
        <aside class="flex flex-col gap-8">
            <section aria-labelledby=related_label class="flex flex-col gap-2">
                <h2 id=related_id class="px-1 text-[13px] font-medium">
                    "Related articles"
                </h2>
                <ul class="flex flex-col">{related_rows}</ul>
            </section>
            <section aria-label="Contact support" class=contact_class>
                <div class="flex items-center gap-3">
                    <Avatar seed=CONTACT.person class="size-9" />
                    <div class="flex min-w-0 flex-col">
                        <p class="text-[13px] font-medium">"Still stuck?"</p>
                        <p class="text-muted-foreground text-xs">
                            {format!("{}, {}", CONTACT.person, CONTACT.role)}
                        </p>
                    </div>
                </div>
                <p class="text-muted-foreground text-[13px] text-pretty">{CONTACT.lead}</p>
                <div class="flex flex-wrap gap-2">
                    <Button size=ButtonSize::Sm href=CONTACT.chat_href>
                        "Start a chat"
                    </Button>
                    <Button size=ButtonSize::Sm variant=ButtonVariant::Outline href=CONTACT.email_href>
                        "Email us"
                    </Button>
                </div>
            </section>
        </aside>
    }
    .into_any();
    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=root
                class="bg-background text-foreground @container min-h-dvh w-full"
            >
                <div class="mx-auto flex max-w-5xl flex-col gap-6 px-4 py-6 @2xl:px-8 @2xl:py-8">
                    {header}
                    {trail}
                    <div class="grid gap-10 @3xl:grid-cols-[minmax(0,1fr)_18rem] @3xl:gap-12">
                        {article}
                        {aside}
                    </div>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
