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

use dioxus::prelude::*;
use wasm_split_helpers::{SplitLoaderError, wasm_split};
use web_sys as _;

use crate::bundle_pages::{bundle_page_at, bundle_view_page, presented_bundle_at};
use crate::bundles::group_page::BundleGroupPage;
use crate::bundles::index_page::BundleIndexPage;
use crate::bundles::present_page::BundlePresentPage;
use crate::bundles::{bundle_group_at, bundle_kind_at};
use crate::component_catalog::component_catalog_page_at;
use crate::component_pages::{component_page_at, component_view_page};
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
use crate::site::framework_switch::use_chosen_framework_provider;
use crate::site::not_found::NotFound;
use crate::site::site_shell::SiteShell;
use crate::site::palette::{PaletteRules, use_palette_provider};
use crate::site::theme::use_theme_provider;
use crate::themes::ThemesPage;
use crate::themes::model::share::THEMES_PATH;

const HOME_PATH: &str = "/";

const CATALOGUE_PATH: &str = "/kit";

const KIT_BACK_LABEL: &str = "Primitives";

const BARE_SHELL: &str = "font-[system-ui,-apple-system,'Segoe_UI',Roboto,'Helvetica_Neue',Arial,sans-serif] bg-background text-foreground min-h-screen antialiased";

fn main() {
    dioxus::launch(App);
}

fn path_of(route: &str) -> &str {
    let end = route.find(['?', '#']);
    let Some(end) = end else {
        return route;
    };
    &route[..end]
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

fn home_view() -> Element {
    rsx! {
        HomePage {}
    }
}

#[wasm_split(page_home, fallible)]
fn home_part() -> Result<Demo, SplitLoaderError> {
    Ok(home_view)
}

fn themes_view() -> Element {
    rsx! {
        SiteShell { ThemesPage {} }
    }
}

#[wasm_split(page_themes, fallible)]
fn themes_part() -> Result<Demo, SplitLoaderError> {
    Ok(themes_view)
}

fn mcp_view() -> Element {
    rsx! {
        SiteShell { McpPage {} }
    }
}

#[wasm_split(page_mcp, fallible)]
fn mcp_part() -> Result<Demo, SplitLoaderError> {
    Ok(mcp_view)
}

fn docs_view() -> Element {
    let route = history().current_route();
    let path = path_of(&route);
    let page = docs_page_at(path).expect("page_at found this address in the docs");
    rsx! {
        DocsLayout { page }
    }
}

#[wasm_split(page_docs, fallible)]
fn docs_part() -> Result<Demo, SplitLoaderError> {
    Ok(docs_view)
}

fn page_at(path: &str) -> Element {
    if path == HOME_PATH {
        return lazy_demo(|| Box::pin(home_part()));
    }
    if path == CATALOGUE_PATH {
        return rsx! {
            SiteShell { KitPage {} }
        };
    }
    if path == THEMES_PATH {
        return lazy_demo(|| Box::pin(themes_part()));
    }
    if path == MCP_PAGE_PATH {
        return lazy_demo(|| Box::pin(mcp_part()));
    }
    if let Some((item, unit)) = kit_item_at(path) {
        return kit_view_page(item, unit);
    }
    if let Some((item, entry)) = docs_item_at(path) {
        return docs_view_page(item, entry);
    }
    if let Some(page) = component_catalog_page_at(path) {
        return page;
    }
    if docs_page_at(path).is_some() {
        return lazy_demo(|| Box::pin(docs_part()));
    }
    if let Some(page) = component_page_at(path) {
        return component_view_page(page);
    }
    if let Some(kind) = bundle_kind_at(path) {
        return rsx! {
            SiteShell {
                BundleIndexPage { kind }
            }
        };
    }
    if let Some((kind, group)) = bundle_group_at(path) {
        return rsx! {
            SiteShell {
                BundleGroupPage { kind, group }
            }
        };
    }
    if let Some(page) = presented_bundle_at(path) {
        return rsx! {
            BundlePresentPage { page }
        };
    }
    if let Some(page) = bundle_page_at(path) {
        return bundle_view_page(page);
    }
    #[cfg(feature = "worst-case")]
    if let Some(page) = worst_case::worst_case_page_at(path) {
        return page;
    }
    rsx! {
        NotFound {}
    }
}

#[component]
fn App() -> Element {
    use_theme_provider();
    use_palette_provider();
    use_chosen_framework_provider();
    let route = history().current_route();
    let path = path_of(&route);
    let page = page_at(path);
    rsx! {
        PaletteRules {}
        div { class: "isolate min-h-screen",
            TooltipProvider {
                div { class: BARE_SHELL,
                    {page}
                    Toaster {}
                }
            }
        }
    }
}

fn kit_view_page(item: &'static RegistryItem, unit: &'static KitUnit) -> Element {
    let page_title = format!("{} - ndekoui", item.title);
    let back_href = kit_anchor_path_of(item.name);
    let demo = unit.demo;
    rsx! {
        document::Title { "{page_title}" }
        ItemPresentation {
            title: item.title,
            item_name: item.name,
            back_label: KIT_BACK_LABEL,
            back_href,
            width: unit.width,
            {demo()}
        }
    }
}

fn docs_view_page(item: &'static RegistryItem, entry: &'static DocsExample) -> Element {
    let page_title = format!("{} - {} - ndekoui", entry.title, entry.page_title);
    let back_href = docs_anchor_path_of(entry.slug, entry.anchor);
    let demo = entry.demo;
    rsx! {
        document::Title { "{page_title}" }
        ItemPresentation {
            title: entry.title,
            item_name: item.name,
            example: entry.example,
            back_label: entry.page_title,
            back_href,
            width: PreviewWidth::Full,
            {demo()}
        }
    }
}
