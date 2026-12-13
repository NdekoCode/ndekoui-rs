//! The components of the `event_calendar` category, read from the registry
//! itself, so the gallery shows the very code that `cargo ndekoui add` copies
//! into a project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/leptos/components/event_calendar/event_calendar_01.rs"]
pub mod event_calendar_01;
#[path = "../../../../../registry/leptos/components/event_calendar/event_calendar_02.rs"]
pub mod event_calendar_02;
#[path = "../../../../../registry/leptos/components/event_calendar/event_calendar_03.rs"]
pub mod event_calendar_03;
#[path = "../../../../../registry/leptos/components/event_calendar/event_calendar_04.rs"]
pub mod event_calendar_04;
#[path = "../../../../../registry/leptos/components/event_calendar/event_calendar_05.rs"]
pub mod event_calendar_05;
#[path = "../../../../../registry/leptos/components/event_calendar/event_calendar_06.rs"]
pub mod event_calendar_06;
#[path = "../../../../../registry/leptos/components/event_calendar/event_calendar_07.rs"]
pub mod event_calendar_07;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/leptos/components/event_calendar/parts"]
pub mod parts {
    #[path = "agenda_view.rs"]
    pub mod agenda_view;
    #[path = "calendar_dnd_context.rs"]
    pub mod calendar_dnd_context;
    #[path = "calendar_header.rs"]
    pub mod calendar_header;
    #[path = "calendar_time.rs"]
    pub mod calendar_time;
    #[path = "constants.rs"]
    pub mod constants;
    #[path = "day_events_panel.rs"]
    pub mod day_events_panel;
    #[path = "day_view.rs"]
    pub mod day_view;
    #[path = "draggable_event.rs"]
    pub mod draggable_event;
    #[path = "droppable_cell.rs"]
    pub mod droppable_cell;
    #[path = "event_calendar.rs"]
    pub mod event_calendar;
    #[path = "event_dialog.rs"]
    pub mod event_dialog;
    #[path = "event_item.rs"]
    pub mod event_item;
    #[path = "event_list_row.rs"]
    pub mod event_list_row;
    #[path = "index.rs"]
    pub mod index;
    #[path = "mini_month.rs"]
    pub mod mini_month;
    #[path = "month_view.rs"]
    pub mod month_view;
    #[path = "navigation.rs"]
    pub mod navigation;
    #[path = "sample_events.rs"]
    pub mod sample_events;
    #[path = "time_grid.rs"]
    pub mod time_grid;
    #[path = "types.rs"]
    pub mod types;
    #[path = "use_current_time_indicator.rs"]
    pub mod use_current_time_indicator;
    #[path = "use_event_editor.rs"]
    pub mod use_event_editor;
    #[path = "use_event_list.rs"]
    pub mod use_event_list;
    #[path = "use_event_visibility.rs"]
    pub mod use_event_visibility;
    #[path = "use_roving_day.rs"]
    pub mod use_roving_day;
    #[path = "utils.rs"]
    pub mod utils;
    #[path = "view_switcher.rs"]
    pub mod view_switcher;
    #[path = "week_view.rs"]
    pub mod week_view;
    #[path = "year_view.rs"]
    pub mod year_view;
}
