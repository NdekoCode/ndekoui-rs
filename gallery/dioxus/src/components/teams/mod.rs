//! The components of the `teams` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/teams/teams_01.rs"]
pub mod teams_01;
#[path = "../../../../../registry/dioxus/components/teams/teams_02.rs"]
pub mod teams_02;
#[path = "../../../../../registry/dioxus/components/teams/teams_03.rs"]
pub mod teams_03;
#[path = "../../../../../registry/dioxus/components/teams/teams_04.rs"]
pub mod teams_04;
#[path = "../../../../../registry/dioxus/components/teams/teams_05.rs"]
pub mod teams_05;
#[path = "../../../../../registry/dioxus/components/teams/teams_06.rs"]
pub mod teams_06;
#[path = "../../../../../registry/dioxus/components/teams/teams_07.rs"]
pub mod teams_07;
#[path = "../../../../../registry/dioxus/components/teams/teams_08.rs"]
pub mod teams_08;
#[path = "../../../../../registry/dioxus/components/teams/teams_09.rs"]
pub mod teams_09;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/teams/parts"]
pub mod parts {
    #[path = "avatar_stack.rs"]
    pub mod avatar_stack;
    #[path = "collapse.rs"]
    pub mod collapse;
    #[path = "morph_label.rs"]
    pub mod morph_label;
    #[path = "people.rs"]
    pub mod people;
    #[path = "presence_avatar.rs"]
    pub mod presence_avatar;
    #[path = "role_menu.rs"]
    pub mod role_menu;
    #[path = "segments.rs"]
    pub mod segments;
    #[path = "sliding_count.rs"]
    pub mod sliding_count;
    #[path = "swap.rs"]
    pub mod swap;
    #[path = "team_tile.rs"]
    pub mod team_tile;
    #[path = "teams.rs"]
    pub mod teams;
}
