pub mod accordion;
pub mod activity;
pub mod agent;
pub mod ai_studio;
pub mod alert;
pub mod answer;
pub mod aside;
pub mod assistant;
pub mod audio_player;
pub mod auth_kit;
pub mod avatar;
pub mod avatar_generator;
pub mod background;
pub mod badge;
pub mod banner;
pub mod blocks_agent_chat;
pub mod blocks_agent_ops;
pub mod blocks_agent_review;
pub mod blocks_ai_data;
pub mod blocks_ai_product;
pub mod blocks_ai_studio;
pub mod blocks_app_shells;
pub mod blocks_auth;
pub mod blocks_automations;
pub mod blocks_billing;
pub mod blocks_blog;
pub mod blocks_boards;
pub mod blocks_calendars;
pub mod blocks_changelog;
pub mod blocks_chat;
pub mod blocks_contact;
pub mod blocks_crypto;
pub mod blocks_ctas;
pub mod blocks_dashboards;
pub mod blocks_docs;
pub mod blocks_empty_states;
pub mod blocks_error_pages;
pub mod blocks_faqs;
pub mod blocks_features;
pub mod blocks_filters;
pub mod blocks_footers;
pub mod blocks_headers;
pub mod blocks_help_center;
pub mod blocks_heroes;
pub mod blocks_integrations;
pub mod blocks_legal;
pub mod blocks_logo_clouds;
pub mod blocks_maps;
pub mod blocks_notifications;
pub mod blocks_onboarding;
pub mod blocks_page_headers;
pub mod blocks_pricing;
pub mod blocks_search;
pub mod blocks_settings;
pub mod blocks_stats;
pub mod blocks_task_detail;
pub mod blocks_task_lists;
pub mod blocks_team;
pub mod blocks_team_sections;
pub mod blocks_testimonials;
pub mod blocks_trading;
pub mod blocks_workflows;
pub mod breadcrumb;
pub mod button;
pub mod calendar_date_picker;
pub mod card;
pub mod carousel;
pub mod cascader;
pub mod chart;
pub mod checkbox;
pub mod color_picker;
pub mod command_palette;
pub mod comment;
pub mod context_menu;
pub mod crypto;
pub mod data_grid;
pub mod dialog;
pub mod diff_viewer;
pub mod dock;
pub mod drawer;
pub mod dropdown;
pub mod editor;
pub mod effect;
pub mod emoji_picker;
pub mod event_calendar;
pub mod file_upload;
pub mod gantt;
pub mod illustration;
pub mod image_cropper;
pub mod input;
pub mod kanban;
pub mod loading;
pub mod menubar;
pub mod modal;
pub mod navbar;
pub mod notes;
pub mod notification;
pub mod number_field;
pub mod pagination;
pub mod payment;
pub mod phone_input;
pub mod popover;
pub mod prompt;
pub mod query_builder;
pub mod questionnaire;
pub mod radio;
pub mod rating;
pub mod resizable;
pub mod review;
pub mod run;
pub mod scrollspy;
pub mod select;
pub mod sidebar;
pub mod signature;
pub mod slider;
pub mod sortable;
pub mod stepper;
pub mod subtask;
pub mod switch;
pub mod table;
pub mod tabs;
pub mod tags_input;
pub mod teams;
pub mod templates_agent_operations;
pub mod templates_agent_workspaces;
pub mod templates_apps;
pub mod templates_auth;
pub mod templates_auth_flows;
pub mod templates_changelog;
pub mod templates_chat;
pub mod templates_contact;
pub mod templates_dashboards;
pub mod templates_docs;
pub mod templates_inbox;
pub mod templates_landing_pages;
pub mod templates_pricing;
pub mod templates_settings;
pub mod templates_team_workspace;
pub mod templates_workflow_builder;
pub mod text_effect;
pub mod textarea;
pub mod time_picker;
pub mod timeline;
pub mod tooltip;
pub mod tour;
pub mod trace;
pub mod trading;
pub mod tree;
pub mod user_menu;
pub mod video_player;
pub mod voice;
pub mod workspace_switcher;

use crate::stage::Page;
use crate::{docs, kit};

pub const SHELVES: &[(&str, &[Page])] = &[
    ("docs", docs::PAGES),
    ("kit", kit::PAGES),
    ("accordion", accordion::PAGES),
    ("activity", activity::PAGES),
    ("agent", agent::PAGES),
    ("ai_studio", ai_studio::PAGES),
    ("alert", alert::PAGES),
    ("answer", answer::PAGES),
    ("aside", aside::PAGES),
    ("assistant", assistant::PAGES),
    ("audio_player", audio_player::PAGES),
    ("auth_kit", auth_kit::PAGES),
    ("avatar", avatar::PAGES),
    ("avatar_generator", avatar_generator::PAGES),
    ("background", background::PAGES),
    ("badge", badge::PAGES),
    ("banner", banner::PAGES),
    ("blocks_agent_chat", blocks_agent_chat::PAGES),
    ("blocks_agent_ops", blocks_agent_ops::PAGES),
    ("blocks_agent_review", blocks_agent_review::PAGES),
    ("blocks_ai_data", blocks_ai_data::PAGES),
    ("blocks_ai_product", blocks_ai_product::PAGES),
    ("blocks_ai_studio", blocks_ai_studio::PAGES),
    ("blocks_app_shells", blocks_app_shells::PAGES),
    ("blocks_auth", blocks_auth::PAGES),
    ("blocks_automations", blocks_automations::PAGES),
    ("blocks_billing", blocks_billing::PAGES),
    ("blocks_blog", blocks_blog::PAGES),
    ("blocks_boards", blocks_boards::PAGES),
    ("blocks_calendars", blocks_calendars::PAGES),
    ("blocks_changelog", blocks_changelog::PAGES),
    ("blocks_chat", blocks_chat::PAGES),
    ("blocks_contact", blocks_contact::PAGES),
    ("blocks_crypto", blocks_crypto::PAGES),
    ("blocks_ctas", blocks_ctas::PAGES),
    ("blocks_dashboards", blocks_dashboards::PAGES),
    ("blocks_docs", blocks_docs::PAGES),
    ("blocks_empty_states", blocks_empty_states::PAGES),
    ("blocks_error_pages", blocks_error_pages::PAGES),
    ("blocks_faqs", blocks_faqs::PAGES),
    ("blocks_features", blocks_features::PAGES),
    ("blocks_filters", blocks_filters::PAGES),
    ("blocks_footers", blocks_footers::PAGES),
    ("blocks_headers", blocks_headers::PAGES),
    ("blocks_help_center", blocks_help_center::PAGES),
    ("blocks_heroes", blocks_heroes::PAGES),
    ("blocks_integrations", blocks_integrations::PAGES),
    ("blocks_legal", blocks_legal::PAGES),
    ("blocks_logo_clouds", blocks_logo_clouds::PAGES),
    ("blocks_maps", blocks_maps::PAGES),
    ("blocks_notifications", blocks_notifications::PAGES),
    ("blocks_onboarding", blocks_onboarding::PAGES),
    ("blocks_page_headers", blocks_page_headers::PAGES),
    ("blocks_pricing", blocks_pricing::PAGES),
    ("blocks_search", blocks_search::PAGES),
    ("blocks_settings", blocks_settings::PAGES),
    ("blocks_stats", blocks_stats::PAGES),
    ("blocks_task_detail", blocks_task_detail::PAGES),
    ("blocks_task_lists", blocks_task_lists::PAGES),
    ("blocks_team", blocks_team::PAGES),
    ("blocks_team_sections", blocks_team_sections::PAGES),
    ("blocks_testimonials", blocks_testimonials::PAGES),
    ("blocks_trading", blocks_trading::PAGES),
    ("blocks_workflows", blocks_workflows::PAGES),
    ("breadcrumb", breadcrumb::PAGES),
    ("button", button::PAGES),
    ("calendar_date_picker", calendar_date_picker::PAGES),
    ("card", card::PAGES),
    ("carousel", carousel::PAGES),
    ("cascader", cascader::PAGES),
    ("chart", chart::PAGES),
    ("checkbox", checkbox::PAGES),
    ("color_picker", color_picker::PAGES),
    ("command_palette", command_palette::PAGES),
    ("comment", comment::PAGES),
    ("context_menu", context_menu::PAGES),
    ("crypto", crypto::PAGES),
    ("data_grid", data_grid::PAGES),
    ("dialog", dialog::PAGES),
    ("diff_viewer", diff_viewer::PAGES),
    ("dock", dock::PAGES),
    ("drawer", drawer::PAGES),
    ("dropdown", dropdown::PAGES),
    ("editor", editor::PAGES),
    ("effect", effect::PAGES),
    ("emoji_picker", emoji_picker::PAGES),
    ("event_calendar", event_calendar::PAGES),
    ("file_upload", file_upload::PAGES),
    ("gantt", gantt::PAGES),
    ("illustration", illustration::PAGES),
    ("image_cropper", image_cropper::PAGES),
    ("input", input::PAGES),
    ("kanban", kanban::PAGES),
    ("loading", loading::PAGES),
    ("menubar", menubar::PAGES),
    ("modal", modal::PAGES),
    ("navbar", navbar::PAGES),
    ("notes", notes::PAGES),
    ("notification", notification::PAGES),
    ("number_field", number_field::PAGES),
    ("pagination", pagination::PAGES),
    ("payment", payment::PAGES),
    ("phone_input", phone_input::PAGES),
    ("popover", popover::PAGES),
    ("prompt", prompt::PAGES),
    ("query_builder", query_builder::PAGES),
    ("questionnaire", questionnaire::PAGES),
    ("radio", radio::PAGES),
    ("rating", rating::PAGES),
    ("resizable", resizable::PAGES),
    ("review", review::PAGES),
    ("run", run::PAGES),
    ("scrollspy", scrollspy::PAGES),
    ("select", select::PAGES),
    ("sidebar", sidebar::PAGES),
    ("signature", signature::PAGES),
    ("slider", slider::PAGES),
    ("sortable", sortable::PAGES),
    ("stepper", stepper::PAGES),
    ("subtask", subtask::PAGES),
    ("switch", switch::PAGES),
    ("table", table::PAGES),
    ("tabs", tabs::PAGES),
    ("tags_input", tags_input::PAGES),
    ("teams", teams::PAGES),
    (
        "templates_agent_operations",
        templates_agent_operations::PAGES,
    ),
    (
        "templates_agent_workspaces",
        templates_agent_workspaces::PAGES,
    ),
    ("templates_apps", templates_apps::PAGES),
    ("templates_auth", templates_auth::PAGES),
    ("templates_auth_flows", templates_auth_flows::PAGES),
    ("templates_changelog", templates_changelog::PAGES),
    ("templates_chat", templates_chat::PAGES),
    ("templates_contact", templates_contact::PAGES),
    ("templates_dashboards", templates_dashboards::PAGES),
    ("templates_docs", templates_docs::PAGES),
    ("templates_inbox", templates_inbox::PAGES),
    ("templates_landing_pages", templates_landing_pages::PAGES),
    ("templates_pricing", templates_pricing::PAGES),
    ("templates_settings", templates_settings::PAGES),
    ("templates_team_workspace", templates_team_workspace::PAGES),
    (
        "templates_workflow_builder",
        templates_workflow_builder::PAGES,
    ),
    ("text_effect", text_effect::PAGES),
    ("textarea", textarea::PAGES),
    ("time_picker", time_picker::PAGES),
    ("timeline", timeline::PAGES),
    ("tooltip", tooltip::PAGES),
    ("tour", tour::PAGES),
    ("trace", trace::PAGES),
    ("trading", trading::PAGES),
    ("tree", tree::PAGES),
    ("user_menu", user_menu::PAGES),
    ("video_player", video_player::PAGES),
    ("voice", voice::PAGES),
    ("workspace_switcher", workspace_switcher::PAGES),
];
