use leptos::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};

use super::data::{CATEGORIES, FooterCategory, FooterLink};

const LINK: &str = "text-foreground/80 hover:text-foreground focus-visible:ring-ring/25 rounded-sm text-[13px] transition-colors outline-none focus-visible:ring-[3px]";

fn link_of(link: &'static FooterLink) -> impl IntoView + use<> {
    let href = link.href;
    view! {
        <li>
            <a href=href class=LINK>{link.label}</a>
        </li>
    }
}

fn category_of(category: &'static FooterCategory) -> impl IntoView + use<> {
    let links = move || {
        let links = category.links.iter().map(link_of);
        links.collect_view()
    };
    let value = category.title;
    let text = category.title;
    view! {
        <AccordionItem value=value>
            <AccordionTrigger>{text}</AccordionTrigger>
            <AccordionContent>
                <ul class="flex flex-col gap-2.5 pb-1">{links}</ul>
            </AccordionContent>
        </AccordionItem>
    }
}

fn link_of_2(link: &'static FooterLink) -> impl IntoView + use<> {
    let href = link.href;
    view! {
        <li>
            <a href=href class=LINK>{link.label}</a>
        </li>
    }
}

fn category_of_2(category: &'static FooterCategory) -> impl IntoView + use<> {
    let links = category.links.iter().map(link_of_2);
    let links = links.collect_view();
    view! {
        <div class="flex flex-col gap-3">
            <h2 class="text-muted-foreground text-xs font-medium">{category.title}</h2>
            <ul class="flex flex-col gap-2">{links}</ul>
        </div>
    }
}

#[component]
pub fn Sitemap() -> impl IntoView {
    let categories = move || {
        let categories = CATEGORIES.iter().map(category_of);
        categories.collect_view()
    };
    let categories_2 = CATEGORIES.iter().map(category_of_2);
    let categories_2 = categories_2.collect_view();
    view! {
        <nav aria-label="Footer">
            <Accordion class="sm:hidden">{categories}</Accordion>
            <div class="hidden gap-x-6 gap-y-10 sm:grid sm:grid-cols-3 lg:grid-cols-5">
                {categories_2}
            </div>
        </nav>
    }
}
