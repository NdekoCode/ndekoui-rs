mod bundle_pages;
mod bundles;
mod component_catalog;
mod component_pages;
mod components;
mod docs;
mod docs_pages;
mod home;
mod item_presentation;
mod kit;
mod lazy_demo;
mod mcp;
mod registry;
mod site;
mod themes;
#[cfg(feature = "worst-case")]
mod worst_case;

use leptos::prelude::*;
use wasm_split_helpers::{SplitLoaderError, wasm_split};

use crate::bundle_pages::{BundleViewPage, bundle_page_at, presented_bundle_at};
use crate::bundles::group_page::BundleGroupPage;
use crate::bundles::index_page::BundleIndexPage;
use crate::bundles::present_page::BundlePresentPage;
use crate::bundles::{bundle_group_at, bundle_kind_at};
use crate::component_catalog::component_catalog_page_at;
use crate::component_pages::{ComponentViewPage, component_page_at};
use crate::components::ui::sonner::Toaster;
use crate::components::ui::tooltip::TooltipProvider;
use crate::docs::{DocsExample, docs_anchor_path_of, docs_example_at, motion_item_name_of};
use crate::docs_pages::{DocsLayout, docs_page_at};
use crate::home::HomePage;
use crate::item_presentation::ItemPresentation;
use crate::kit::page::KitPage;
use crate::kit::{KIT_VIEW_PREFIX, KitUnit, PreviewWidth, kit_anchor_path_of, kit_unit_of};
use crate::lazy_demo::{Demo, lazy_demo};
use crate::mcp::McpPage;
use crate::mcp::content::MCP_PAGE_PATH;
use crate::registry::{RegistryItem, registry_item_of};
use crate::site::framework_switch::provide_chosen_framework;
use crate::site::not_found::NotFound;
use crate::site::palette::{PaletteRules, provide_palette};
use crate::site::site_shell::SiteShell;
use crate::site::theme::provide_theme;
use crate::themes::ThemesPage;
use crate::themes::model::share::THEMES_PATH;

const HOME_PATH: &str = "/";

const CATALOGUE_PATH: &str = "/kit";

const KIT_BACK_LABEL: &str = "Primitives";

const BARE_SHELL: &str = "font-[system-ui,-apple-system,'Segoe_UI',Roboto,'Helvetica_Neue',Arial,sans-serif] bg-background text-foreground min-h-screen antialiased";

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

fn kit_item_at(path: &str) -> Option<(&'static RegistryItem, &'static KitUnit)> {
    let name = path.strip_prefix(KIT_VIEW_PREFIX)?;
    let item = registry_item_of(name)?;
    let unit = kit_unit_of(name)?;
    Some((item, unit))
}

fn docs_item_at(path: &str) -> Option<(&'static RegistryItem, &'static DocsExample)> {
    let entry = docs_example_at(path)?;
    let item_name = motion_item_name_of(entry.slug);
    let item = registry_item_of(&item_name)?;
    Some((item, entry))
}

fn current_path() -> String {
    let location = window().location();
    location.pathname().unwrap_or_default()
}

fn home_view() -> AnyView {
    view! { <HomePage /> }.into_any()
}

#[wasm_split(page_home, fallible)]
fn home_part() -> Result<Demo, SplitLoaderError> {
    Ok(home_view)
}

fn themes_view() -> AnyView {
    view! {
        <SiteShell>
            <ThemesPage />
        </SiteShell>
    }
    .into_any()
}

#[wasm_split(page_themes, fallible)]
fn themes_part() -> Result<Demo, SplitLoaderError> {
    Ok(themes_view)
}

fn mcp_view() -> AnyView {
    view! {
        <SiteShell>
            <McpPage />
        </SiteShell>
    }
    .into_any()
}

#[wasm_split(page_mcp, fallible)]
fn mcp_part() -> Result<Demo, SplitLoaderError> {
    Ok(mcp_view)
}

fn docs_view() -> AnyView {
    let path = current_path();
    let page = docs_page_at(&path).expect("page_at found this address in the docs");
    view! { <DocsLayout page /> }.into_any()
}

#[wasm_split(page_docs, fallible)]
fn docs_part() -> Result<Demo, SplitLoaderError> {
    Ok(docs_view)
}

fn page_at(path: &str) -> AnyView {
    if path == HOME_PATH {
        return lazy_demo(|| Box::pin(home_part()));
    }
    if path == CATALOGUE_PATH {
        return view! {
            <SiteShell>
                <KitPage />
            </SiteShell>
        }
        .into_any();
    }
    if path == THEMES_PATH {
        return lazy_demo(|| Box::pin(themes_part()));
    }
    if path == MCP_PAGE_PATH {
        return lazy_demo(|| Box::pin(mcp_part()));
    }
    if let Some((item, unit)) = kit_item_at(path) {
        return view! { <KitViewPage item unit /> }.into_any();
    }
    if let Some((item, entry)) = docs_item_at(path) {
        return view! { <DocsViewPage item entry /> }.into_any();
    }
    if let Some(page) = component_catalog_page_at(path) {
        return page;
    }
    if docs_page_at(path).is_some() {
        return lazy_demo(|| Box::pin(docs_part()));
    }
    if let Some(page) = component_page_at(path) {
        return view! { <ComponentViewPage page /> }.into_any();
    }
    if let Some(kind) = bundle_kind_at(path) {
        return view! {
            <SiteShell>
                <BundleIndexPage kind />
            </SiteShell>
        }
        .into_any();
    }
    if let Some((kind, group)) = bundle_group_at(path) {
        return view! {
            <SiteShell>
                <BundleGroupPage kind group />
            </SiteShell>
        }
        .into_any();
    }
    if let Some(page) = presented_bundle_at(path) {
        return view! { <BundlePresentPage page /> }.into_any();
    }
    if let Some(page) = bundle_page_at(path) {
        return view! { <BundleViewPage page /> }.into_any();
    }
    #[cfg(feature = "worst-case")]
    if let Some(page) = worst_case::worst_case_page_at(path) {
        return page;
    }
    view! { <NotFound /> }.into_any()
}

#[component]
fn App() -> impl IntoView {
    provide_theme();
    provide_palette();
    provide_chosen_framework();
    let path = current_path();
    let page = page_at(&path);
    view! {
        <PaletteRules />
        <div class="isolate min-h-screen">
            <TooltipProvider>
                <div class=BARE_SHELL>{page}<Toaster /></div>
            </TooltipProvider>
        </div>
    }
}

#[component]
fn KitViewPage(item: &'static RegistryItem, unit: &'static KitUnit) -> impl IntoView {
    let page_title = format!("{} - ndekoui", item.title);
    document().set_title(&page_title);
    let back_href = kit_anchor_path_of(item.name);
    let demo = unit.demo;
    view! {
        <ItemPresentation
            title=item.title
            item_name=item.name
            back_label=KIT_BACK_LABEL
            back_href
            width=unit.width
        >
            {demo()}
        </ItemPresentation>
    }
}

#[component]
fn DocsViewPage(item: &'static RegistryItem, entry: &'static DocsExample) -> impl IntoView {
    let page_title = format!("{} - {} - ndekoui", entry.title, entry.page_title);
    document().set_title(&page_title);
    let back_href = docs_anchor_path_of(entry.slug, entry.anchor);
    let demo = entry.demo;
    view! {
        <ItemPresentation
            title=entry.title
            item_name=item.name
            example=entry.example
            back_label=entry.page_title
            back_href
            width=PreviewWidth::Full
        >
            {demo()}
        </ItemPresentation>
    }
}
