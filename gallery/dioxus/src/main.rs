//! The Dioxus gallery of ndekoui-rs. The home page is at `/`. The catalogue at
//! `/kit` lists the primitives of the registry in their groups, and each has a
//! page of its own at `/view/kit/<name>`, as on ndekoui's site. So does each
//! example of a docs page whose motion item is ported, at
//! `/view/docs/<slug>/<example>`, each component the translator ported, at
//! `/view/components/<category>/<name>`, and each block and template it
//! ported, alone, at `/view/<kind>/<group>/<name>` and full page at
//! `/view/<kind>/<group>/<name>/present`. `/components` lists the categories
//! of components in their families, and `/components/<category>` shows every
//! component of one. The blocks and the templates are listed at `/blocks` and
//! `/templates`, and each of their groups under it. The colour themes and
//! their generator are at `/themes`, and the setup of the MCP server at
//! `/mcp/connect`.
//! With the `worst-case` feature, the motion items also show worst-case data
//! at `/view/worst-case/<item>`.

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
mod mcp;
mod registry;
mod site;
mod themes;
#[cfg(feature = "worst-case")]
mod worst_case;

use dioxus::prelude::*;
// Completes the browser APIs dioxus-web asks for (see `Cargo.toml`).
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
use crate::mcp::McpPage;
use crate::mcp::content::MCP_PAGE_PATH;
use crate::registry::{RegistryItem, registry_item_of};
use crate::site::not_found::NotFound;
use crate::site::site_shell::SiteShell;
use crate::site::theme::use_theme_provider;
use crate::themes::ThemesPage;
use crate::themes::model::share::THEMES_PATH;

const HOME_PATH: &str = "/";

/// The address of the catalogue, which the links back from a primitive's
/// page point to, as on ndekoui's site.
const CATALOGUE_PATH: &str = "/kit";

/// What the link back from a primitive's page is called.
const KIT_BACK_LABEL: &str = "Primitives";

/// The frame of every page, as ndekoui's `BareShell` draws it.
const BARE_SHELL: &str = "font-[system-ui,-apple-system,'Segoe_UI',Roboto,'Helvetica_Neue',Arial,sans-serif] bg-background text-foreground min-h-screen antialiased";

fn main() {
    dioxus::launch(App);
}

/// The path of an address, without its query or its fragment.
fn path_of(route: &str) -> &str {
    let end = route.find(['?', '#']);
    let Some(end) = end else {
        return route;
    };
    &route[..end]
}

/// The registry item that `path` names and the demo that shows it, when
/// both exist.
fn kit_item_at(path: &str) -> Option<(&'static RegistryItem, &'static KitUnit)> {
    let name = path.strip_prefix(KIT_VIEW_PREFIX)?;
    let item = registry_item_of(name)?;
    let unit = kit_unit_of(name)?;
    Some((item, unit))
}

/// The docs example that `path` names and the registry item of the motion
/// item it shows, when both exist.
fn docs_item_at(path: &str) -> Option<(&'static RegistryItem, &'static DocsExample)> {
    let entry = docs_example_at(path)?;
    let item_name = motion_item_name_of(entry.slug);
    let item = registry_item_of(&item_name)?;
    Some((item, entry))
}

/// The page `path` asks for: the home page, the catalogue in the site's
/// frame, as `app/kit/layout.tsx` frames it, a primitive's own page, the page
/// of a docs example, a page of the documentation, a page of the component catalogue, a component's own
/// page, a listing of blocks or templates, a block's or a template's pages, or
/// the page that says it does not exist.
fn page_at(path: &str) -> Element {
    if path == HOME_PATH {
        return rsx! {
            HomePage {}
        };
    }
    if path == CATALOGUE_PATH {
        return rsx! {
            SiteShell { KitPage {} }
        };
    }
    if path == THEMES_PATH {
        return rsx! {
            SiteShell { ThemesPage {} }
        };
    }
    if path == MCP_PAGE_PATH {
        return rsx! {
            SiteShell { McpPage {} }
        };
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
    if let Some(page) = docs_page_at(path) {
        return rsx! {
            DocsLayout { page }
        };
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

/// The page the address asks for, in the frame every page shares, whose
/// tooltips follow one another as in ndekoui's `BareShell`. The address is
/// read from Dioxus's history, which leaves out the folder the gallery is
/// served from, if any.
#[component]
fn App() -> Element {
    use_theme_provider();
    let route = history().current_route();
    let path = path_of(&route);
    let page = page_at(path);
    rsx! {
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

/// One primitive alone on its page, as `app/view/kit/[name]/page.tsx` shows
/// it.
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

/// One example of a docs page alone on its page, as
/// `app/view/docs/[slug]/[example]/page.tsx` shows it.
fn docs_view_page(item: &'static RegistryItem, entry: &'static DocsExample) -> Element {
    let page_title = format!("{} - {} - ndekoui", entry.title, entry.page_title);
    let back_href = docs_anchor_path_of(entry.slug, entry.anchor);
    let demo = entry.demo;
    rsx! {
        document::Title { "{page_title}" }
        ItemPresentation {
            title: entry.title,
            item_name: item.name,
            back_label: entry.page_title,
            back_href,
            width: PreviewWidth::Full,
            {demo()}
        }
    }
}
