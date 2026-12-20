pub mod data;
pub mod legal_model;
pub mod section_index;

use leptos::html::Article;
use leptos::prelude::*;
use ndekoui_leptos::Orientation;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsTab as TabsTabPrimitive,
};
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::window_scroll::scroll_window_to;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use self::data::{ContentBlock, DOCUMENTS, LegalDocument, LegalSection, ListItem, PAGE};
use self::legal_model::{document_id_of, document_of, reading_time_of, section_dom_id_of};
use self::section_index::{SectionIndex, use_current_section};

const ARTICLE_ID: &str = "legal-01-document";

const SCROLL_MARGIN_PX: f64 = 32.0;

const TAB: &str = "text-muted-foreground hover:text-foreground data-active:text-foreground focus-visible:ring-ring/25 relative z-10 flex h-8 w-full cursor-pointer items-center rounded-md px-2.5 text-start text-[13px] font-medium transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const INDICATOR: &str = "bg-foreground/[0.05] dark:bg-foreground/[0.07] pointer-events-none absolute top-0 left-0 h-(--active-tab-height) w-full translate-y-(--active-tab-top) rounded-md transition-[translate,height] duration-300 ease-(--ease-out-strong)";

const CONTACT_LINK: &str = "text-primary-ink focus-visible:ring-ring/25 rounded-sm underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]";

const CROSSFADE_TRANSITION: Transition =
    Transition::tween(0.22, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const CROSSFADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(4.0),
        ..Target::NONE
    },
    transition: CROSSFADE_TRANSITION,
    delay: 0.0,
    exit_transition: CROSSFADE_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: CROSSFADE_TRANSITION,
    delay: 0.0,
    exit_transition: CROSSFADE_TRANSITION,
    exit_delay: 0.0,
};

fn crossfade_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    CROSSFADE_VARIANTS
}

fn tab_id_of(document_id: &str) -> String {
    format!("legal-01-tab-{document_id}")
}

/// The labels the trigger shows for the documents.
fn document_labels() -> Vec<ItemLabel> {
    let labels = DOCUMENTS
        .iter()
        .map(|legal_document| ItemLabel::new(legal_document.id.to_string(), legal_document.title));
    labels.collect()
}

fn document_option_of(legal_document: &'static LegalDocument) -> impl IntoView + use<> {
    let value = legal_document.id.to_string();
    view! { <SelectItem value=value>{legal_document.title}</SelectItem> }
}

fn tab_of(legal_document: &'static LegalDocument) -> impl IntoView + use<> {
    let value = legal_document.id;
    let id = tab_id_of(legal_document.id);
    view! {
        <TabsTabPrimitive value=value id=id attr:aria-controls=ARTICLE_ID class=TAB>
            {legal_document.title}
        </TabsTabPrimitive>
    }
}

fn list_item_of(item: &'static ListItem) -> impl IntoView + use<> {
    let term = format!("{}:", item.term);
    view! {
        <li class="text-pretty">
            <span class="text-foreground font-medium">{term}</span>
            " "
            {item.text}
        </li>
    }
}

fn block_of(block: &'static ContentBlock) -> AnyView {
    match block {
        ContentBlock::Paragraph(text) => view! { <p class="text-pretty">{*text}</p> }.into_any(),
        ContentBlock::List(items) => {
            let rows = items.iter().map(list_item_of).collect_view();
            view! {
                <ul class="marker:text-muted-foreground flex list-disc flex-col gap-2 ps-5">
                    {rows}
                </ul>
            }
            .into_any()
        }
    }
}

fn summary_line_of(line: &&'static str) -> impl IntoView + use<> {
    let text = *line;
    view! { <li class="text-pretty">{text}</li> }
}

fn section_of(document_id: &'static str, section: &'static LegalSection) -> impl IntoView + use<> {
    let dom_id = section_dom_id_of(document_id, section.id);
    let labelled_by = dom_id.clone();
    let blocks = section.blocks.iter().map(block_of).collect_view();
    view! {
        <section aria-labelledby=labelled_by>
            <h3
                id=dom_id
                tabindex="-1"
                class="scroll-mt-8 text-base font-semibold text-balance outline-none"
            >
                {section.title}
            </h3>
            <div class="text-muted-foreground mt-3 flex flex-col gap-3 text-sm leading-relaxed">
                {blocks}
            </div>
        </section>
    }
}

#[component]
fn DocumentBody(legal_document: &'static LegalDocument) -> impl IntoView {
    let reading_time = reading_time_of(legal_document);
    let effective_line = format!("Effective {} · {reading_time}", legal_document.effective);
    let summary = legal_document
        .summary
        .iter()
        .map(summary_line_of)
        .collect_view();
    let sections = legal_document
        .sections
        .iter()
        .map(|section| section_of(legal_document.id, section))
        .collect_view();
    let contact_href = format!("mailto:{}", PAGE.contact);
    view! {
        <div class="flex flex-col gap-8">
            <div class="flex flex-col gap-1">
                <h2 class="text-xl font-semibold text-balance">{legal_document.title}</h2>
                <p class="text-muted-foreground text-xs">{effective_line}</p>
            </div>
            <section
                aria-label="In short"
                class="bg-foreground/[0.025] flex flex-col gap-2 rounded-xl p-4"
            >
                <h3 class="text-primary-ink text-xs font-medium">"In short"</h3>
                <ul class="marker:text-muted-foreground flex list-disc flex-col gap-1.5 ps-5 text-[13px] leading-relaxed">
                    {summary}
                </ul>
            </section>
            {sections}
            <p class="text-muted-foreground text-[13px]">
                "Questions about this document go to "
                <a href=contact_href class=CONTACT_LINK>
                    {PAGE.contact}
                </a>
            </p>
        </div>
    }
}

/// One document of the swap, entering and leaving its place.
#[component]
fn SwapRow(
    document_id: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let legal_document = document_of(document_id);
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            <DocumentBody legal_document=legal_document />
        </div>
    }
}

/// A new document starts at its title, so a reader deep in the last one does not land mid-text.
fn bring_article_into_view(article: NodeRef<Article>) {
    let Some(article) = article.get_untracked() else {
        return;
    };
    let top = article.get_bounding_client_rect().top();
    if top >= 0.0 {
        return;
    }
    let scroll_y = window().scroll_y().unwrap_or_default();
    let target = scroll_y + top - SCROLL_MARGIN_PX;
    scroll_window_to(target, "auto");
}

/// Terms, privacy and cookie policies in one page: a vertical list of documents whose indicator
/// travels to the open one, each document with a short summary, and an index whose marker follows
/// the section being read.
#[component]
pub fn Legal01() -> impl IntoView {
    let document_id = RwSignal::new(DOCUMENTS[0].id);
    let article = NodeRef::<Article>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let crossfade_variants =
        Signal::derive(move || crossfade_variants_of(should_reduce_motion.get()));
    let current_section_id = use_current_section(document_id.into());
    let swap = use_swap(Signal::from(document_id), |id: &&'static str| *id);
    let open_document = move |value: String| {
        let Some(id) = document_id_of(&value) else {
            return;
        };
        document_id.set(id);
        bring_article_into_view(article);
    };
    let pick_option = move |value: Option<String>| {
        let Some(value) = value else {
            return;
        };
        open_document(value);
    };
    let tab_value = Signal::derive(move || document_id.get().to_string());
    let option_value = Signal::derive(move || Some(document_id.get().to_string()));
    let labelled_by = move || tab_id_of(document_id.get());
    // Select and Tabs build their children again, so the rows come from closures.
    let options = move || {
        let options = DOCUMENTS.iter().map(document_option_of);
        options.collect_view()
    };
    let tabs = move || {
        let tabs = DOCUMENTS.iter().map(tab_of);
        tabs.collect_view()
    };
    let section_index = move || {
        let id = document_id.get();
        view! { <SectionIndex document_id=id current_id=current_section_id /> }
    };
    // Parts as `AnyView`, so the page's view type stays shallow enough to compile.
    let header = view! {
        <header class="flex max-w-2xl flex-col gap-3">
            <p class="text-primary-ink text-xs font-medium">{PAGE.eyebrow}</p>
            <h1 class="text-2xl font-semibold text-balance sm:text-3xl">{PAGE.title}</h1>
            <p class="text-muted-foreground text-base text-pretty">{PAGE.description}</p>
            <p class="text-muted-foreground text-xs">{PAGE.notice}</p>
        </header>
    }
    .into_any();
    let navigation = view! {
        <div class="lg:sticky lg:top-8 lg:self-start">
            <div class="lg:hidden">
                <Select
                    items=document_labels()
                    value=option_value
                    on_value_change=pick_option
                >
                    <SelectTrigger attr:aria-label="Document" class="w-full">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>{options}</SelectContent>
                </Select>
            </div>
            <TabsPrimitive
                value=tab_value
                on_value_change=open_document
                orientation=Orientation::Vertical
                class="hidden lg:block"
            >
                <TabsListPrimitive
                    attr:aria-label="Documents"
                    class="relative flex flex-col gap-0.5"
                >
                    {tabs}
                    <TabsIndicatorPrimitive class=INDICATOR />
                </TabsListPrimitive>
            </TabsPrimitive>
        </div>
    }
    .into_any();
    let article_view = view! {
        <article
            node_ref=article
            id=ARTICLE_ID
            role="tabpanel"
            aria-labelledby=labelled_by
            class="max-w-2xl min-w-0"
        >
            <AnimatedSize content_class="relative">
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <SwapRow
                        document_id=row.item
                        presence=row.presence
                        motion=crossfade_variants
                    />
                </For>
            </AnimatedSize>
        </article>
    }
    .into_any();
    view! {
        <div class="bg-background text-foreground min-h-dvh w-full">
            <div class="mx-auto w-full max-w-6xl px-4 py-12 sm:px-6 lg:px-8 lg:py-16">
                {header}
                <div class="mt-10 grid gap-8 lg:grid-cols-[11rem_minmax(0,1fr)] lg:gap-12 xl:grid-cols-[11rem_minmax(0,1fr)_11rem]">
                    {navigation}
                    {article_view}
                    <aside class="hidden xl:sticky xl:top-8 xl:block xl:self-start">
                        {section_index}
                    </aside>
                </div>
            </div>
        </div>
    }
}
