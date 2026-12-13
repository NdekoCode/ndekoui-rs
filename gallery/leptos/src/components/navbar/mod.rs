//! The components of the `navbar` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/leptos/components/navbar/navbar_01.rs"]
pub mod navbar_01;
#[path = "../../../../../registry/leptos/components/navbar/navbar_02.rs"]
pub mod navbar_02;
#[path = "../../../../../registry/leptos/components/navbar/navbar_03.rs"]
pub mod navbar_03;
#[path = "../../../../../registry/leptos/components/navbar/navbar_04.rs"]
pub mod navbar_04;
#[path = "../../../../../registry/leptos/components/navbar/navbar_05.rs"]
pub mod navbar_05;
#[path = "../../../../../registry/leptos/components/navbar/navbar_06.rs"]
pub mod navbar_06;
#[path = "../../../../../registry/leptos/components/navbar/navbar_07.rs"]
pub mod navbar_07;
#[path = "../../../../../registry/leptos/components/navbar/navbar_08.rs"]
pub mod navbar_08;
#[path = "../../../../../registry/leptos/components/navbar/navbar_09.rs"]
pub mod navbar_09;
#[path = "../../../../../registry/leptos/components/navbar/navbar_10.rs"]
pub mod navbar_10;
#[path = "../../../../../registry/leptos/components/navbar/navbar_11.rs"]
pub mod navbar_11;
#[path = "../../../../../registry/leptos/components/navbar/navbar_12.rs"]
pub mod navbar_12;
#[path = "../../../../../registry/leptos/components/navbar/navbar_13.rs"]
pub mod navbar_13;
#[path = "../../../../../registry/leptos/components/navbar/navbar_14.rs"]
pub mod navbar_14;
#[path = "../../../../../registry/leptos/components/navbar/navbar_15.rs"]
pub mod navbar_15;
#[path = "../../../../../registry/leptos/components/navbar/navbar_16.rs"]
pub mod navbar_16;
#[path = "../../../../../registry/leptos/components/navbar/navbar_17.rs"]
pub mod navbar_17;
#[path = "../../../../../registry/leptos/components/navbar/navbar_18.rs"]
pub mod navbar_18;
#[path = "../../../../../registry/leptos/components/navbar/navbar_19.rs"]
pub mod navbar_19;
#[path = "../../../../../registry/leptos/components/navbar/navbar_20.rs"]
pub mod navbar_20;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/leptos/components/navbar/parts"]
pub mod parts {
    #[path = "app_toggle.rs"]
    pub mod app_toggle;
    #[path = "date_picker.rs"]
    pub mod date_picker;
    #[path = "expandable_search.rs"]
    pub mod expandable_search;
    #[path = "filters.rs"]
    pub mod filters;
    #[path = "ghost_select.rs"]
    pub mod ghost_select;
    #[path = "info_menu.rs"]
    pub mod info_menu;
    #[path = "logo.rs"]
    pub mod logo;
    #[path = "mobile_nav.rs"]
    pub mod mobile_nav;
    #[path = "morphing_label.rs"]
    pub mod morphing_label;
    #[path = "nav_links.rs"]
    pub mod nav_links;
    #[path = "notification_menu.rs"]
    pub mod notification_menu;
    #[path = "search_field.rs"]
    pub mod search_field;
    #[path = "settings_menu.rs"]
    pub mod settings_menu;
    #[path = "team_switcher.rs"]
    pub mod team_switcher;
    #[path = "theme_toggle.rs"]
    pub mod theme_toggle;
    #[path = "use_active_link.rs"]
    pub mod use_active_link;
    #[path = "user_menu.rs"]
    pub mod user_menu;
}
