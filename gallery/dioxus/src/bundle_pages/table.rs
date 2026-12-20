//! The page of each block and template the translator ported, in the
//! order of ndekoui's `app/blocks/_generated/index.ts` and
//! `app/templates/_generated/index.ts`, with the title each has there.
//! The translator's `pages.mjs` writes this file: never edit it by hand.

use dioxus::prelude::*;

use super::BundlePage;
use crate::components::blocks::agent_chat_01::AgentChat01;
use crate::components::blocks::agent_chat_02::AgentChat02;
use crate::components::blocks::agent_chat_03::AgentChat03;
use crate::components::blocks::agent_chat_04::AgentChat04;
use crate::components::blocks::agent_ops_01::AgentOps01;
use crate::components::blocks::agent_ops_02::AgentOps02;
use crate::components::blocks::agent_ops_03::AgentOps03;
use crate::components::blocks::agent_ops_04::AgentOps04;
use crate::components::blocks::agent_ops_05::AgentOps05;
use crate::components::blocks::agent_ops_06::AgentOps06;
use crate::components::blocks::agent_ops_07::AgentOps07;
use crate::components::blocks::agent_ops_08::AgentOps08;
use crate::components::blocks::agent_ops_09::AgentOps09;
use crate::components::blocks::agent_review_01::AgentReview01;
use crate::components::blocks::agent_review_02::AgentReview02;
use crate::components::blocks::agent_review_03::AgentReview03;
use crate::components::blocks::agent_review_04::AgentReview04;
use crate::components::blocks::agent_review_05::AgentReview05;
use crate::components::blocks::ai_data_01::AiData01;
use crate::components::blocks::ai_data_02::AiData02;
use crate::components::blocks::ai_data_03::AiData03;
use crate::components::blocks::ai_product_01::AiProduct01;
use crate::components::blocks::ai_product_02::AiProduct02;
use crate::components::blocks::ai_product_03::AiProduct03;
use crate::components::blocks::ai_product_04::AiProduct04;
use crate::components::blocks::ai_product_05::AiProduct05;
use crate::components::blocks::ai_product_06::AiProduct06;
use crate::components::blocks::ai_product_07::AiProduct07;
use crate::components::blocks::app_shells_01::AppShells01;
use crate::components::blocks::app_shells_02::AppShells02;
use crate::components::blocks::app_shells_03::AppShells03;
use crate::components::blocks::auth_01::Auth01;
use crate::components::blocks::auth_02::Auth02;
use crate::components::blocks::auth_03::Auth03;
use crate::components::blocks::auth_04::Auth04;
use crate::components::blocks::automations_01::Automations01;
use crate::components::blocks::billing_01::Billing01;
use crate::components::blocks::blog_01::Blog01;
use crate::components::blocks::blog_02::Blog02;
use crate::components::blocks::boards_01::Boards01;
use crate::components::blocks::boards_02::Boards02;
use crate::components::blocks::boards_03::Boards03;
use crate::components::blocks::calendars_01::Calendars01;
use crate::components::blocks::changelog_01::Changelog01;
use crate::components::blocks::changelog_02::Changelog02;
use crate::components::blocks::changelog_03::Changelog03;
use crate::components::blocks::chat_01::Chat01;
use crate::components::blocks::chat_02::Chat02;
use crate::components::blocks::chat_03::Chat03;
use crate::components::blocks::contact_01::Contact01;
use crate::components::blocks::ctas_01::Ctas01;
use crate::components::blocks::ctas_02::Ctas02;
use crate::components::blocks::ctas_03::Ctas03;
use crate::components::blocks::dashboards_01::Dashboards01;
use crate::components::blocks::dashboards_02::Dashboards02;
use crate::components::blocks::dashboards_03::Dashboards03;
use crate::components::blocks::dashboards_04::Dashboards04;
use crate::components::blocks::docs_01::Docs01;
use crate::components::blocks::empty_states_01::EmptyStates01;
use crate::components::blocks::empty_states_02::EmptyStates02;
use crate::components::blocks::empty_states_03::EmptyStates03;
use crate::components::blocks::empty_states_04::EmptyStates04;
use crate::components::blocks::error_pages_01::ErrorPages01;
use crate::components::blocks::error_pages_02::ErrorPages02;
use crate::components::blocks::error_pages_03::ErrorPages03;
use crate::components::blocks::faqs_01::Faqs01;
use crate::components::blocks::faqs_02::Faqs02;
use crate::components::blocks::faqs_03::Faqs03;
use crate::components::blocks::features_01::Features01;
use crate::components::blocks::features_02::Features02;
use crate::components::blocks::features_03::Features03;
use crate::components::blocks::features_04::Features04;
use crate::components::blocks::features_05::Features05;
use crate::components::blocks::filters_01::Filters01;
use crate::components::blocks::footers_01::Footers01;
use crate::components::blocks::footers_02::Footers02;
use crate::components::blocks::footers_03::Footers03;
use crate::components::blocks::footers_04::Footers04;
use crate::components::blocks::footers_05::Footers05;
use crate::components::blocks::headers_01::Headers01;
use crate::components::blocks::headers_02::Headers02;
use crate::components::blocks::help_center_01::HelpCenter01;
use crate::components::blocks::help_center_02::HelpCenter02;
use crate::components::blocks::heroes_01::Heroes01;
use crate::components::blocks::heroes_02::Heroes02;
use crate::components::blocks::heroes_03::Heroes03;
use crate::components::blocks::heroes_04::Heroes04;
use crate::components::blocks::heroes_05::Heroes05;
use crate::components::blocks::heroes_06::Heroes06;
use crate::components::blocks::heroes_07::Heroes07;
use crate::components::blocks::heroes_08::Heroes08;
use crate::components::blocks::heroes_09::Heroes09;
use crate::components::blocks::heroes_10::Heroes10;
use crate::components::blocks::heroes_11::Heroes11;
use crate::components::blocks::heroes_12::Heroes12;
use crate::components::blocks::heroes_13::Heroes13;
use crate::components::blocks::integrations_01::Integrations01;
use crate::components::blocks::integrations_02::Integrations02;
use crate::components::blocks::integrations_03::Integrations03;
use crate::components::blocks::integrations_04::Integrations04;
use crate::components::blocks::legal_01::Legal01;
use crate::components::blocks::legal_02::Legal02;
use crate::components::blocks::logo_clouds_01::LogoClouds01;
use crate::components::blocks::logo_clouds_02::LogoClouds02;
use crate::components::blocks::maps_01::Maps01;
use crate::components::blocks::maps_02::Maps02;
use crate::components::blocks::notifications_01::Notifications01;
use crate::components::blocks::notifications_02::Notifications02;
use crate::components::blocks::notifications_03::Notifications03;
use crate::components::blocks::notifications_04::Notifications04;
use crate::components::blocks::onboarding_01::Onboarding01;
use crate::components::blocks::onboarding_02::Onboarding02;
use crate::components::blocks::onboarding_03::Onboarding03;
use crate::components::blocks::page_headers_01::PageHeaders01;
use crate::components::blocks::pricing_01::Pricing01;
use crate::components::blocks::pricing_02::Pricing02;
use crate::components::blocks::pricing_03::Pricing03;
use crate::components::blocks::pricing_04::Pricing04;
use crate::components::blocks::pricing_05::Pricing05;
use crate::components::blocks::pricing_06::Pricing06;
use crate::components::blocks::search_01::Search01;
use crate::components::blocks::settings_01::Settings01;
use crate::components::blocks::settings_02::Settings02;
use crate::components::blocks::settings_03::Settings03;
use crate::components::blocks::settings_04::Settings04;
use crate::components::blocks::settings_05::Settings05;
use crate::components::blocks::settings_06::Settings06;
use crate::components::blocks::settings_07::Settings07;
use crate::components::blocks::stats_01::Stats01;
use crate::components::blocks::stats_02::Stats02;
use crate::components::blocks::task_detail_01::TaskDetail01;
use crate::components::blocks::task_detail_02::TaskDetail02;
use crate::components::blocks::task_detail_03::TaskDetail03;
use crate::components::blocks::task_detail_04::TaskDetail04;
use crate::components::blocks::task_lists_01::TaskLists01;
use crate::components::blocks::task_lists_02::TaskLists02;
use crate::components::blocks::team_01::Team01;
use crate::components::blocks::team_02::Team02;
use crate::components::blocks::team_03::Team03;
use crate::components::blocks::team_04::Team04;
use crate::components::blocks::team_sections_01::TeamSections01;
use crate::components::blocks::team_sections_02::TeamSections02;
use crate::components::blocks::team_sections_03::TeamSections03;
use crate::components::blocks::testimonials_01::Testimonials01;
use crate::components::blocks::testimonials_02::Testimonials02;
use crate::components::blocks::testimonials_03::Testimonials03;
use crate::components::blocks::testimonials_04::Testimonials04;
use crate::components::blocks::testimonials_05::Testimonials05;
use crate::components::blocks::workflows_01::Workflows01;
use crate::components::blocks::workflows_02::Workflows02;
use crate::components::templates::application_01::Application01;
use crate::components::templates::application_02::Application02;
use crate::components::templates::application_03::Application03;
use crate::components::templates::application_04::Application04;
use crate::components::templates::application_05::Application05;
use crate::components::templates::application_06::Application06;
use crate::components::templates::application_07::Application07;
use crate::components::templates::application_08::Application08;
use crate::components::templates::application_09::Application09;
use crate::components::templates::application_10::Application10;
use crate::components::templates::application_11::Application11;
use crate::components::templates::application_12::Application12;
use crate::components::templates::application_13::Application13;
use crate::components::templates::application_14::Application14;
use crate::components::templates::application_15::Application15;
use crate::components::templates::application_16::Application16;
use crate::components::templates::marketing_03::Marketing03;
use crate::components::templates::marketing_04::Marketing04;
use crate::components::templates::marketing_05::Marketing05;
use crate::components::templates::marketing_06::Marketing06;
use crate::components::templates::marketing_07::Marketing07;

/// Every ported block's and template's page, in the order of their
/// indexes. Each field keeps a line of its own.
#[rustfmt::skip]
pub const BUNDLE_PAGES: &[BundlePage] = &[
    BundlePage {
        kind: "blocks",
        group: "agent-chat",
        name: "agent-chat-01",
        title: "Agent chat with its run",
        demo: agent_chat_01,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-chat",
        name: "agent-chat-02",
        title: "Chat with an artifact",
        demo: agent_chat_02,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-chat",
        name: "agent-chat-03",
        title: "Agent canvas",
        demo: agent_chat_03,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-chat",
        name: "agent-chat-04",
        title: "Voice mode",
        demo: agent_chat_04,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-ops",
        name: "agent-ops-01",
        title: "Agents overview",
        demo: agent_ops_01,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-ops",
        name: "agent-ops-02",
        title: "Evals before shipping",
        demo: agent_ops_02,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-ops",
        name: "agent-ops-03",
        title: "AI service status",
        demo: agent_ops_03,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-ops",
        name: "agent-ops-04",
        title: "MCP servers",
        demo: agent_ops_04,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-ops",
        name: "agent-ops-05",
        title: "MCP install",
        demo: agent_ops_05,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-ops",
        name: "agent-ops-06",
        title: "Webhooks",
        demo: agent_ops_06,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-ops",
        name: "agent-ops-07",
        title: "Agent builder",
        demo: agent_ops_07,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-ops",
        name: "agent-ops-08",
        title: "Agent board",
        demo: agent_ops_08,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-ops",
        name: "agent-ops-09",
        title: "Run pivot",
        demo: agent_ops_09,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-review",
        name: "agent-review-01",
        title: "Task to merge",
        demo: agent_review_01,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-review",
        name: "agent-review-02",
        title: "Code review with agent replies",
        demo: agent_review_02,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-review",
        name: "agent-review-03",
        title: "Document extract",
        demo: agent_review_03,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-review",
        name: "agent-review-04",
        title: "Computer use session",
        demo: agent_review_04,
    },
    BundlePage {
        kind: "blocks",
        group: "agent-review",
        name: "agent-review-05",
        title: "Agents in a document",
        demo: agent_review_05,
    },
    BundlePage {
        kind: "blocks",
        group: "ai-data",
        name: "ai-data-01",
        title: "Table you can ask",
        demo: ai_data_01,
    },
    BundlePage {
        kind: "blocks",
        group: "ai-data",
        name: "ai-data-02",
        title: "Calendar with an assistant",
        demo: ai_data_02,
    },
    BundlePage {
        kind: "blocks",
        group: "ai-data",
        name: "ai-data-03",
        title: "Sorted support inbox",
        demo: ai_data_03,
    },
    BundlePage {
        kind: "blocks",
        group: "ai-product",
        name: "ai-product-01",
        title: "Usage and limits",
        demo: ai_product_01,
    },
    BundlePage {
        kind: "blocks",
        group: "ai-product",
        name: "ai-product-02",
        title: "Home for an AI app",
        demo: ai_product_02,
    },
    BundlePage {
        kind: "blocks",
        group: "ai-product",
        name: "ai-product-03",
        title: "Leads an agent enriches",
        demo: ai_product_03,
    },
    BundlePage {
        kind: "blocks",
        group: "ai-product",
        name: "ai-product-04",
        title: "Launch perks",
        demo: ai_product_04,
    },
    BundlePage {
        kind: "blocks",
        group: "ai-product",
        name: "ai-product-05",
        title: "Before and after in one bar",
        demo: ai_product_05,
    },
    BundlePage {
        kind: "blocks",
        group: "ai-product",
        name: "ai-product-06",
        title: "App shelf",
        demo: ai_product_06,
    },
    BundlePage {
        kind: "blocks",
        group: "ai-product",
        name: "ai-product-07",
        title: "Direction picker",
        demo: ai_product_07,
    },
    BundlePage {
        kind: "blocks",
        group: "app-shells",
        name: "app-shells-01",
        title: "Sidebar and inset panel",
        demo: app_shells_01,
    },
    BundlePage {
        kind: "blocks",
        group: "app-shells",
        name: "app-shells-02",
        title: "Icon rail sidebar",
        demo: app_shells_02,
    },
    BundlePage {
        kind: "blocks",
        group: "app-shells",
        name: "app-shells-03",
        title: "Settings mode",
        demo: app_shells_03,
    },
    BundlePage {
        kind: "blocks",
        group: "auth",
        name: "auth-01",
        title: "Sign in with a one-time code",
        demo: auth_01,
    },
    BundlePage {
        kind: "blocks",
        group: "auth",
        name: "auth-02",
        title: "Sign up with live password rules",
        demo: auth_02,
    },
    BundlePage {
        kind: "blocks",
        group: "auth",
        name: "auth-03",
        title: "Reset password",
        demo: auth_03,
    },
    BundlePage {
        kind: "blocks",
        group: "auth",
        name: "auth-04",
        title: "Sign in and pick a workspace",
        demo: auth_04,
    },
    BundlePage {
        kind: "blocks",
        group: "automations",
        name: "automations-01",
        title: "Rule builder",
        demo: automations_01,
    },
    BundlePage {
        kind: "blocks",
        group: "billing",
        name: "billing-01",
        title: "Usage with a spending cap",
        demo: billing_01,
    },
    BundlePage {
        kind: "blocks",
        group: "blog",
        name: "blog-01",
        title: "Blog index",
        demo: blog_01,
    },
    BundlePage {
        kind: "blocks",
        group: "blog",
        name: "blog-02",
        title: "Blog post",
        demo: blog_02,
    },
    BundlePage {
        kind: "blocks",
        group: "boards",
        name: "boards-01",
        title: "Kanban board",
        demo: boards_01,
    },
    BundlePage {
        kind: "blocks",
        group: "boards",
        name: "boards-02",
        title: "Board with hidden columns and filters",
        demo: boards_02,
    },
    BundlePage {
        kind: "blocks",
        group: "boards",
        name: "boards-03",
        title: "Board with limits and swimlanes",
        demo: boards_03,
    },
    BundlePage {
        kind: "blocks",
        group: "calendars",
        name: "calendars-01",
        title: "Calendar app",
        demo: calendars_01,
    },
    BundlePage {
        kind: "blocks",
        group: "changelog",
        name: "changelog-01",
        title: "Release list with Load more",
        demo: changelog_01,
    },
    BundlePage {
        kind: "blocks",
        group: "changelog",
        name: "changelog-02",
        title: "Changelog by month",
        demo: changelog_02,
    },
    BundlePage {
        kind: "blocks",
        group: "changelog",
        name: "changelog-03",
        title: "What’s new popover",
        demo: changelog_03,
    },
    BundlePage {
        kind: "blocks",
        group: "chat",
        name: "chat-01",
        title: "Conversation about a page",
        demo: chat_01,
    },
    BundlePage {
        kind: "blocks",
        group: "chat",
        name: "chat-02",
        title: "Prompt composer",
        demo: chat_02,
    },
    BundlePage {
        kind: "blocks",
        group: "chat",
        name: "chat-03",
        title: "Reasoning and tool calls",
        demo: chat_03,
    },
    BundlePage {
        kind: "blocks",
        group: "contact",
        name: "contact-01",
        title: "Contact form with validation",
        demo: contact_01,
    },
    BundlePage {
        kind: "blocks",
        group: "ctas",
        name: "ctas-01",
        title: "Call to action band",
        demo: ctas_01,
    },
    BundlePage {
        kind: "blocks",
        group: "ctas",
        name: "ctas-02",
        title: "Install command card",
        demo: ctas_02,
    },
    BundlePage {
        kind: "blocks",
        group: "ctas",
        name: "ctas-03",
        title: "Call to action with a queue",
        demo: ctas_03,
    },
    BundlePage {
        kind: "blocks",
        group: "dashboards",
        name: "dashboards-01",
        title: "Overview with a figures band",
        demo: dashboards_01,
    },
    BundlePage {
        kind: "blocks",
        group: "dashboards",
        name: "dashboards-02",
        title: "Weekly report",
        demo: dashboards_02,
    },
    BundlePage {
        kind: "blocks",
        group: "dashboards",
        name: "dashboards-03",
        title: "Project health",
        demo: dashboards_03,
    },
    BundlePage {
        kind: "blocks",
        group: "dashboards",
        name: "dashboards-04",
        title: "Retention cohorts",
        demo: dashboards_04,
    },
    BundlePage {
        kind: "blocks",
        group: "docs",
        name: "docs-01",
        title: "Docs page",
        demo: docs_01,
    },
    BundlePage {
        kind: "blocks",
        group: "empty-states",
        name: "empty-states-01",
        title: "Empty list with one action",
        demo: empty_states_01,
    },
    BundlePage {
        kind: "blocks",
        group: "empty-states",
        name: "empty-states-02",
        title: "Search with no results",
        demo: empty_states_02,
    },
    BundlePage {
        kind: "blocks",
        group: "empty-states",
        name: "empty-states-03",
        title: "Block that failed to load",
        demo: empty_states_03,
    },
    BundlePage {
        kind: "blocks",
        group: "empty-states",
        name: "empty-states-04",
        title: "Empty states with a scene",
        demo: empty_states_04,
    },
    BundlePage {
        kind: "blocks",
        group: "error-pages",
        name: "error-pages-01",
        title: "Page not found",
        demo: error_pages_01,
    },
    BundlePage {
        kind: "blocks",
        group: "error-pages",
        name: "error-pages-02",
        title: "Server error",
        demo: error_pages_02,
    },
    BundlePage {
        kind: "blocks",
        group: "error-pages",
        name: "error-pages-03",
        title: "Maintenance",
        demo: error_pages_03,
    },
    BundlePage {
        kind: "blocks",
        group: "faqs",
        name: "faqs-01",
        title: "Grouped questions beside the title",
        demo: faqs_01,
    },
    BundlePage {
        kind: "blocks",
        group: "faqs",
        name: "faqs-02",
        title: "Centered questions with a contact line",
        demo: faqs_02,
    },
    BundlePage {
        kind: "blocks",
        group: "faqs",
        name: "faqs-03",
        title: "Searchable questions",
        demo: faqs_03,
    },
    BundlePage {
        kind: "blocks",
        group: "features",
        name: "features-01",
        title: "Alternating feature rows",
        demo: features_01,
    },
    BundlePage {
        kind: "blocks",
        group: "features",
        name: "features-02",
        title: "Six small features",
        demo: features_02,
    },
    BundlePage {
        kind: "blocks",
        group: "features",
        name: "features-03",
        title: "Feature list with a live preview",
        demo: features_03,
    },
    BundlePage {
        kind: "blocks",
        group: "features",
        name: "features-04",
        title: "Live features",
        demo: features_04,
    },
    BundlePage {
        kind: "blocks",
        group: "features",
        name: "features-05",
        title: "A planner that hands work to agents",
        demo: features_05,
    },
    BundlePage {
        kind: "blocks",
        group: "filters",
        name: "filters-01",
        title: "Amount filter over a histogram",
        demo: filters_01,
    },
    BundlePage {
        kind: "blocks",
        group: "footers",
        name: "footers-01",
        title: "Footer with categories and a newsletter",
        demo: footers_01,
    },
    BundlePage {
        kind: "blocks",
        group: "footers",
        name: "footers-02",
        title: "Compact footer",
        demo: footers_02,
    },
    BundlePage {
        kind: "blocks",
        group: "footers",
        name: "footers-03",
        title: "Footer with a wordmark",
        demo: footers_03,
    },
    BundlePage {
        kind: "blocks",
        group: "footers",
        name: "footers-04",
        title: "Footer with a folding sitemap",
        demo: footers_04,
    },
    BundlePage {
        kind: "blocks",
        group: "footers",
        name: "footers-05",
        title: "Footer with a closing call to action",
        demo: footers_05,
    },
    BundlePage {
        kind: "blocks",
        group: "headers",
        name: "headers-01",
        title: "Navbar with a sliding menu panel",
        demo: headers_01,
    },
    BundlePage {
        kind: "blocks",
        group: "headers",
        name: "headers-02",
        title: "Minimal floating navbar",
        demo: headers_02,
    },
    BundlePage {
        kind: "blocks",
        group: "help-center",
        name: "help-center-01",
        title: "Help center",
        demo: help_center_01,
    },
    BundlePage {
        kind: "blocks",
        group: "help-center",
        name: "help-center-02",
        title: "Help article",
        demo: help_center_02,
    },
    BundlePage {
        kind: "blocks",
        group: "heroes",
        name: "heroes-01",
        title: "Split hero",
        demo: heroes_01,
    },
    BundlePage {
        kind: "blocks",
        group: "heroes",
        name: "heroes-02",
        title: "Centered hero with a live board",
        demo: heroes_02,
    },
    BundlePage {
        kind: "blocks",
        group: "heroes",
        name: "heroes-03",
        title: "Hero with an email capture",
        demo: heroes_03,
    },
    BundlePage {
        kind: "blocks",
        group: "heroes",
        name: "heroes-04",
        title: "Statement hero",
        demo: heroes_04,
    },
    BundlePage {
        kind: "blocks",
        group: "heroes",
        name: "heroes-05",
        title: "Hero with a product view",
        demo: heroes_05,
    },
    BundlePage {
        kind: "blocks",
        group: "heroes",
        name: "heroes-06",
        title: "Hero with a live run",
        demo: heroes_06,
    },
    BundlePage {
        kind: "blocks",
        group: "heroes",
        name: "heroes-07",
        title: "Hero with a chat box",
        demo: heroes_07,
    },
    BundlePage {
        kind: "blocks",
        group: "heroes",
        name: "heroes-08",
        title: "Hero on a grid",
        demo: heroes_08,
    },
    BundlePage {
        kind: "blocks",
        group: "heroes",
        name: "heroes-09",
        title: "Hero with a word pill",
        demo: heroes_09,
    },
    BundlePage {
        kind: "blocks",
        group: "heroes",
        name: "heroes-10",
        title: "Waitlist hero",
        demo: heroes_10,
    },
    BundlePage {
        kind: "blocks",
        group: "heroes",
        name: "heroes-11",
        title: "Typographic hero",
        demo: heroes_11,
    },
    BundlePage {
        kind: "blocks",
        group: "heroes",
        name: "heroes-12",
        title: "Hero with a drawn agent",
        demo: heroes_12,
    },
    BundlePage {
        kind: "blocks",
        group: "heroes",
        name: "heroes-13",
        title: "Cloud of points that follows the page",
        demo: heroes_13,
    },
    BundlePage {
        kind: "blocks",
        group: "integrations",
        name: "integrations-01",
        title: "Integrations directory",
        demo: integrations_01,
    },
    BundlePage {
        kind: "blocks",
        group: "integrations",
        name: "integrations-02",
        title: "Integrations marquee",
        demo: integrations_02,
    },
    BundlePage {
        kind: "blocks",
        group: "integrations",
        name: "integrations-03",
        title: "Integration areas",
        demo: integrations_03,
    },
    BundlePage {
        kind: "blocks",
        group: "integrations",
        name: "integrations-04",
        title: "Tools under glass",
        demo: integrations_04,
    },
    BundlePage {
        kind: "blocks",
        group: "legal",
        name: "legal-01",
        title: "Policies with a section index",
        demo: legal_01,
    },
    BundlePage {
        kind: "blocks",
        group: "legal",
        name: "legal-02",
        title: "Cookie choices",
        demo: legal_02,
    },
    BundlePage {
        kind: "blocks",
        group: "logo-clouds",
        name: "logo-clouds-01",
        title: "Marquee of placeholder marks",
        demo: logo_clouds_01,
    },
    BundlePage {
        kind: "blocks",
        group: "logo-clouds",
        name: "logo-clouds-02",
        title: "Static row of placeholder marks",
        demo: logo_clouds_02,
    },
    BundlePage {
        kind: "blocks",
        group: "maps",
        name: "maps-01",
        title: "Agent activity globe",
        demo: maps_01,
    },
    BundlePage {
        kind: "blocks",
        group: "maps",
        name: "maps-02",
        title: "Map of live runs",
        demo: maps_02,
    },
    BundlePage {
        kind: "blocks",
        group: "notifications",
        name: "notifications-01",
        title: "Inbox from a bell",
        demo: notifications_01,
    },
    BundlePage {
        kind: "blocks",
        group: "notifications",
        name: "notifications-02",
        title: "Toasts in context",
        demo: notifications_02,
    },
    BundlePage {
        kind: "blocks",
        group: "notifications",
        name: "notifications-03",
        title: "In-page notices",
        demo: notifications_03,
    },
    BundlePage {
        kind: "blocks",
        group: "notifications",
        name: "notifications-04",
        title: "Inbox with a reading pane",
        demo: notifications_04,
    },
    BundlePage {
        kind: "blocks",
        group: "onboarding",
        name: "onboarding-01",
        title: "Onboarding checklist",
        demo: onboarding_01,
    },
    BundlePage {
        kind: "blocks",
        group: "onboarding",
        name: "onboarding-02",
        title: "Setup wizard",
        demo: onboarding_02,
    },
    BundlePage {
        kind: "blocks",
        group: "onboarding",
        name: "onboarding-03",
        title: "New workspace with a first agent",
        demo: onboarding_03,
    },
    BundlePage {
        kind: "blocks",
        group: "page-headers",
        name: "page-headers-01",
        title: "Page header that condenses",
        demo: page_headers_01,
    },
    BundlePage {
        kind: "blocks",
        group: "pricing",
        name: "pricing-01",
        title: "Two plans with a billing switch",
        demo: pricing_01,
    },
    BundlePage {
        kind: "blocks",
        group: "pricing",
        name: "pricing-02",
        title: "One plan with a feature table",
        demo: pricing_02,
    },
    BundlePage {
        kind: "blocks",
        group: "pricing",
        name: "pricing-03",
        title: "Seats and usage calculator",
        demo: pricing_03,
    },
    BundlePage {
        kind: "blocks",
        group: "pricing",
        name: "pricing-04",
        title: "Pricing in one sentence",
        demo: pricing_04,
    },
    BundlePage {
        kind: "blocks",
        group: "pricing",
        name: "pricing-05",
        title: "Plan card with a pattern",
        demo: pricing_05,
    },
    BundlePage {
        kind: "blocks",
        group: "pricing",
        name: "pricing-06",
        title: "Plan comparison",
        demo: pricing_06,
    },
    BundlePage {
        kind: "blocks",
        group: "search",
        name: "search-01",
        title: "Search results",
        demo: search_01,
    },
    BundlePage {
        kind: "blocks",
        group: "settings",
        name: "settings-01",
        title: "Profile form",
        demo: settings_01,
    },
    BundlePage {
        kind: "blocks",
        group: "settings",
        name: "settings-02",
        title: "Notifications by channel",
        demo: settings_02,
    },
    BundlePage {
        kind: "blocks",
        group: "settings",
        name: "settings-03",
        title: "Workspace settings",
        demo: settings_03,
    },
    BundlePage {
        kind: "blocks",
        group: "settings",
        name: "settings-04",
        title: "API keys",
        demo: settings_04,
    },
    BundlePage {
        kind: "blocks",
        group: "settings",
        name: "settings-05",
        title: "Security",
        demo: settings_05,
    },
    BundlePage {
        kind: "blocks",
        group: "settings",
        name: "settings-06",
        title: "License keys",
        demo: settings_06,
    },
    BundlePage {
        kind: "blocks",
        group: "settings",
        name: "settings-07",
        title: "Billing",
        demo: settings_07,
    },
    BundlePage {
        kind: "blocks",
        group: "stats",
        name: "stats-01",
        title: "Figures band",
        demo: stats_01,
    },
    BundlePage {
        kind: "blocks",
        group: "stats",
        name: "stats-02",
        title: "Results section",
        demo: stats_02,
    },
    BundlePage {
        kind: "blocks",
        group: "task-detail",
        name: "task-detail-01",
        title: "Task drawer",
        demo: task_detail_01,
    },
    BundlePage {
        kind: "blocks",
        group: "task-detail",
        name: "task-detail-02",
        title: "Task page with a property rail",
        demo: task_detail_02,
    },
    BundlePage {
        kind: "blocks",
        group: "task-detail",
        name: "task-detail-03",
        title: "Task with work tabs",
        demo: task_detail_03,
    },
    BundlePage {
        kind: "blocks",
        group: "task-detail",
        name: "task-detail-04",
        title: "Task with a conversation pane",
        demo: task_detail_04,
    },
    BundlePage {
        kind: "blocks",
        group: "task-lists",
        name: "task-lists-01",
        title: "Grouped task list",
        demo: task_lists_01,
    },
    BundlePage {
        kind: "blocks",
        group: "task-lists",
        name: "task-lists-02",
        title: "Task list with bulk edits",
        demo: task_lists_02,
    },
    BundlePage {
        kind: "blocks",
        group: "team",
        name: "team-01",
        title: "Member cards on one grid",
        demo: team_01,
    },
    BundlePage {
        kind: "blocks",
        group: "team",
        name: "team-02",
        title: "Member table",
        demo: team_02,
    },
    BundlePage {
        kind: "blocks",
        group: "team",
        name: "team-03",
        title: "Invite flow",
        demo: team_03,
    },
    BundlePage {
        kind: "blocks",
        group: "team",
        name: "team-04",
        title: "Team overview",
        demo: team_04,
    },
    BundlePage {
        kind: "blocks",
        group: "team-sections",
        name: "team-sections-01",
        title: "Team grid",
        demo: team_sections_01,
    },
    BundlePage {
        kind: "blocks",
        group: "team-sections",
        name: "team-sections-02",
        title: "Team list",
        demo: team_sections_02,
    },
    BundlePage {
        kind: "blocks",
        group: "team-sections",
        name: "team-sections-03",
        title: "Team showcase",
        demo: team_sections_03,
    },
    BundlePage {
        kind: "blocks",
        group: "testimonials",
        name: "testimonials-01",
        title: "Quote wall",
        demo: testimonials_01,
    },
    BundlePage {
        kind: "blocks",
        group: "testimonials",
        name: "testimonials-02",
        title: "Quote carousel",
        demo: testimonials_02,
    },
    BundlePage {
        kind: "blocks",
        group: "testimonials",
        name: "testimonials-03",
        title: "One large quote",
        demo: testimonials_03,
    },
    BundlePage {
        kind: "blocks",
        group: "testimonials",
        name: "testimonials-04",
        title: "Quote stage",
        demo: testimonials_04,
    },
    BundlePage {
        kind: "blocks",
        group: "testimonials",
        name: "testimonials-05",
        title: "Quotes with results",
        demo: testimonials_05,
    },
    BundlePage {
        kind: "blocks",
        group: "workflows",
        name: "workflows-01",
        title: "Workflow builder",
        demo: workflows_01,
    },
    BundlePage {
        kind: "blocks",
        group: "workflows",
        name: "workflows-02",
        title: "Node graph editor",
        demo: workflows_02,
    },
    BundlePage {
        kind: "templates",
        group: "agent-operations",
        name: "application-07",
        title: "Agent operations",
        demo: application_07,
    },
    BundlePage {
        kind: "templates",
        group: "agent-workspaces",
        name: "application-06",
        title: "Agent workspace",
        demo: application_06,
    },
    BundlePage {
        kind: "templates",
        group: "agent-workspaces",
        name: "application-10",
        title: "Research agent",
        demo: application_10,
    },
    BundlePage {
        kind: "templates",
        group: "agent-workspaces",
        name: "application-12",
        title: "Coding agent",
        demo: application_12,
    },
    BundlePage {
        kind: "templates",
        group: "agent-workspaces",
        name: "application-13",
        title: "Agent start screen",
        demo: application_13,
    },
    BundlePage {
        kind: "templates",
        group: "auth",
        name: "application-04",
        title: "Sign in",
        demo: application_04,
    },
    BundlePage {
        kind: "templates",
        group: "changelog",
        name: "marketing-04",
        title: "Changelog page",
        demo: marketing_04,
    },
    BundlePage {
        kind: "templates",
        group: "chat",
        name: "application-05",
        title: "Assistant",
        demo: application_05,
    },
    BundlePage {
        kind: "templates",
        group: "chat",
        name: "application-08",
        title: "Chat with run details",
        demo: application_08,
    },
    BundlePage {
        kind: "templates",
        group: "contact",
        name: "marketing-05",
        title: "Contact page",
        demo: marketing_05,
    },
    BundlePage {
        kind: "templates",
        group: "dashboards",
        name: "application-09",
        title: "AI app dashboard",
        demo: application_09,
    },
    BundlePage {
        kind: "templates",
        group: "dashboards",
        name: "application-15",
        title: "CRM overview",
        demo: application_15,
    },
    BundlePage {
        kind: "templates",
        group: "dashboards",
        name: "application-16",
        title: "Marketing dashboard",
        demo: application_16,
    },
    BundlePage {
        kind: "templates",
        group: "dashboards",
        name: "application-02",
        title: "Analytics",
        demo: application_02,
    },
    BundlePage {
        kind: "templates",
        group: "docs",
        name: "marketing-06",
        title: "Docs site",
        demo: marketing_06,
    },
    BundlePage {
        kind: "templates",
        group: "inbox",
        name: "application-11",
        title: "Support inbox",
        demo: application_11,
    },
    BundlePage {
        kind: "templates",
        group: "landing-pages",
        name: "marketing-07",
        title: "Shared card launch page",
        demo: marketing_07,
    },
    BundlePage {
        kind: "templates",
        group: "pricing",
        name: "marketing-03",
        title: "Per-seat pricing page",
        demo: marketing_03,
    },
    BundlePage {
        kind: "templates",
        group: "settings",
        name: "application-03",
        title: "Settings",
        demo: application_03,
    },
    BundlePage {
        kind: "templates",
        group: "team-workspace",
        name: "application-01",
        title: "Team workspace",
        demo: application_01,
    },
    BundlePage {
        kind: "templates",
        group: "workflow-builder",
        name: "application-14",
        title: "Workflow builder",
        demo: application_14,
    },
];

fn agent_chat_01() -> Element {
    rsx! {
        AgentChat01 {}
    }
}

fn agent_chat_02() -> Element {
    rsx! {
        AgentChat02 {}
    }
}

fn agent_chat_03() -> Element {
    rsx! {
        AgentChat03 {}
    }
}

fn agent_chat_04() -> Element {
    rsx! {
        AgentChat04 {}
    }
}

fn agent_ops_01() -> Element {
    rsx! {
        AgentOps01 {}
    }
}

fn agent_ops_02() -> Element {
    rsx! {
        AgentOps02 {}
    }
}

fn agent_ops_03() -> Element {
    rsx! {
        AgentOps03 {}
    }
}

fn agent_ops_04() -> Element {
    rsx! {
        AgentOps04 {}
    }
}

fn agent_ops_05() -> Element {
    rsx! {
        AgentOps05 {}
    }
}

fn agent_ops_06() -> Element {
    rsx! {
        AgentOps06 {}
    }
}

fn agent_ops_07() -> Element {
    rsx! {
        AgentOps07 {}
    }
}

fn agent_ops_08() -> Element {
    rsx! {
        AgentOps08 {}
    }
}

fn agent_ops_09() -> Element {
    rsx! {
        AgentOps09 {}
    }
}

fn agent_review_01() -> Element {
    rsx! {
        AgentReview01 {}
    }
}

fn agent_review_02() -> Element {
    rsx! {
        AgentReview02 {}
    }
}

fn agent_review_03() -> Element {
    rsx! {
        AgentReview03 {}
    }
}

fn agent_review_04() -> Element {
    rsx! {
        AgentReview04 {}
    }
}

fn agent_review_05() -> Element {
    rsx! {
        AgentReview05 {}
    }
}

fn ai_data_01() -> Element {
    rsx! {
        AiData01 {}
    }
}

fn ai_data_02() -> Element {
    rsx! {
        AiData02 {}
    }
}

fn ai_data_03() -> Element {
    rsx! {
        AiData03 {}
    }
}

fn ai_product_01() -> Element {
    rsx! {
        AiProduct01 {}
    }
}

fn ai_product_02() -> Element {
    rsx! {
        AiProduct02 {}
    }
}

fn ai_product_03() -> Element {
    rsx! {
        AiProduct03 {}
    }
}

fn ai_product_04() -> Element {
    rsx! {
        AiProduct04 {}
    }
}

fn ai_product_05() -> Element {
    rsx! {
        AiProduct05 {}
    }
}

fn ai_product_06() -> Element {
    rsx! {
        AiProduct06 {}
    }
}

fn ai_product_07() -> Element {
    rsx! {
        AiProduct07 {}
    }
}

fn app_shells_01() -> Element {
    rsx! {
        AppShells01 {}
    }
}

fn app_shells_02() -> Element {
    rsx! {
        AppShells02 {}
    }
}

fn app_shells_03() -> Element {
    rsx! {
        AppShells03 {}
    }
}

fn auth_01() -> Element {
    rsx! {
        Auth01 {}
    }
}

fn auth_02() -> Element {
    rsx! {
        Auth02 {}
    }
}

fn auth_03() -> Element {
    rsx! {
        Auth03 {}
    }
}

fn auth_04() -> Element {
    rsx! {
        Auth04 {}
    }
}

fn automations_01() -> Element {
    rsx! {
        Automations01 {}
    }
}

fn billing_01() -> Element {
    rsx! {
        Billing01 {}
    }
}

fn blog_01() -> Element {
    rsx! {
        Blog01 {}
    }
}

fn blog_02() -> Element {
    rsx! {
        Blog02 {}
    }
}

fn boards_01() -> Element {
    rsx! {
        Boards01 {}
    }
}

fn boards_02() -> Element {
    rsx! {
        Boards02 {}
    }
}

fn boards_03() -> Element {
    rsx! {
        Boards03 {}
    }
}

fn calendars_01() -> Element {
    rsx! {
        Calendars01 {}
    }
}

fn changelog_01() -> Element {
    rsx! {
        Changelog01 {}
    }
}

fn changelog_02() -> Element {
    rsx! {
        Changelog02 {}
    }
}

fn changelog_03() -> Element {
    rsx! {
        Changelog03 {}
    }
}

fn chat_01() -> Element {
    rsx! {
        Chat01 {}
    }
}

fn chat_02() -> Element {
    rsx! {
        Chat02 {}
    }
}

fn chat_03() -> Element {
    rsx! {
        Chat03 {}
    }
}

fn contact_01() -> Element {
    rsx! {
        Contact01 {}
    }
}

fn ctas_01() -> Element {
    rsx! {
        Ctas01 {}
    }
}

fn ctas_02() -> Element {
    rsx! {
        Ctas02 {}
    }
}

fn ctas_03() -> Element {
    rsx! {
        Ctas03 {}
    }
}

fn dashboards_01() -> Element {
    rsx! {
        Dashboards01 {}
    }
}

fn dashboards_02() -> Element {
    rsx! {
        Dashboards02 {}
    }
}

fn dashboards_03() -> Element {
    rsx! {
        Dashboards03 {}
    }
}

fn dashboards_04() -> Element {
    rsx! {
        Dashboards04 {}
    }
}

fn docs_01() -> Element {
    rsx! {
        Docs01 {}
    }
}

fn empty_states_01() -> Element {
    rsx! {
        EmptyStates01 {}
    }
}

fn empty_states_02() -> Element {
    rsx! {
        EmptyStates02 {}
    }
}

fn empty_states_03() -> Element {
    rsx! {
        EmptyStates03 {}
    }
}

fn empty_states_04() -> Element {
    rsx! {
        EmptyStates04 {}
    }
}

fn error_pages_01() -> Element {
    rsx! {
        ErrorPages01 {}
    }
}

fn error_pages_02() -> Element {
    rsx! {
        ErrorPages02 {}
    }
}

fn error_pages_03() -> Element {
    rsx! {
        ErrorPages03 {}
    }
}

fn faqs_01() -> Element {
    rsx! {
        Faqs01 {}
    }
}

fn faqs_02() -> Element {
    rsx! {
        Faqs02 {}
    }
}

fn faqs_03() -> Element {
    rsx! {
        Faqs03 {}
    }
}

fn features_01() -> Element {
    rsx! {
        Features01 {}
    }
}

fn features_02() -> Element {
    rsx! {
        Features02 {}
    }
}

fn features_03() -> Element {
    rsx! {
        Features03 {}
    }
}

fn features_04() -> Element {
    rsx! {
        Features04 {}
    }
}

fn features_05() -> Element {
    rsx! {
        Features05 {}
    }
}

fn filters_01() -> Element {
    rsx! {
        Filters01 {}
    }
}

fn footers_01() -> Element {
    rsx! {
        Footers01 {}
    }
}

fn footers_02() -> Element {
    rsx! {
        Footers02 {}
    }
}

fn footers_03() -> Element {
    rsx! {
        Footers03 {}
    }
}

fn footers_04() -> Element {
    rsx! {
        Footers04 {}
    }
}

fn footers_05() -> Element {
    rsx! {
        Footers05 {}
    }
}

fn headers_01() -> Element {
    rsx! {
        Headers01 {}
    }
}

fn headers_02() -> Element {
    rsx! {
        Headers02 {}
    }
}

fn help_center_01() -> Element {
    rsx! {
        HelpCenter01 {}
    }
}

fn help_center_02() -> Element {
    rsx! {
        HelpCenter02 {}
    }
}

fn heroes_01() -> Element {
    rsx! {
        Heroes01 {}
    }
}

fn heroes_02() -> Element {
    rsx! {
        Heroes02 {}
    }
}

fn heroes_03() -> Element {
    rsx! {
        Heroes03 {}
    }
}

fn heroes_04() -> Element {
    rsx! {
        Heroes04 {}
    }
}

fn heroes_05() -> Element {
    rsx! {
        Heroes05 {}
    }
}

fn heroes_06() -> Element {
    rsx! {
        Heroes06 {}
    }
}

fn heroes_07() -> Element {
    rsx! {
        Heroes07 {}
    }
}

fn heroes_08() -> Element {
    rsx! {
        Heroes08 {}
    }
}

fn heroes_09() -> Element {
    rsx! {
        Heroes09 {}
    }
}

fn heroes_10() -> Element {
    rsx! {
        Heroes10 {}
    }
}

fn heroes_11() -> Element {
    rsx! {
        Heroes11 {}
    }
}

fn heroes_12() -> Element {
    rsx! {
        Heroes12 {}
    }
}

fn heroes_13() -> Element {
    rsx! {
        Heroes13 {}
    }
}

fn integrations_01() -> Element {
    rsx! {
        Integrations01 {}
    }
}

fn integrations_02() -> Element {
    rsx! {
        Integrations02 {}
    }
}

fn integrations_03() -> Element {
    rsx! {
        Integrations03 {}
    }
}

fn integrations_04() -> Element {
    rsx! {
        Integrations04 {}
    }
}

fn legal_01() -> Element {
    rsx! {
        Legal01 {}
    }
}

fn legal_02() -> Element {
    rsx! {
        Legal02 {}
    }
}

fn logo_clouds_01() -> Element {
    rsx! {
        LogoClouds01 {}
    }
}

fn logo_clouds_02() -> Element {
    rsx! {
        LogoClouds02 {}
    }
}

fn maps_01() -> Element {
    rsx! {
        Maps01 {}
    }
}

fn maps_02() -> Element {
    rsx! {
        Maps02 {}
    }
}

fn notifications_01() -> Element {
    rsx! {
        Notifications01 {}
    }
}

fn notifications_02() -> Element {
    rsx! {
        Notifications02 {}
    }
}

fn notifications_03() -> Element {
    rsx! {
        Notifications03 {}
    }
}

fn notifications_04() -> Element {
    rsx! {
        Notifications04 {}
    }
}

fn onboarding_01() -> Element {
    rsx! {
        Onboarding01 {}
    }
}

fn onboarding_02() -> Element {
    rsx! {
        Onboarding02 {}
    }
}

fn onboarding_03() -> Element {
    rsx! {
        Onboarding03 {}
    }
}

fn page_headers_01() -> Element {
    rsx! {
        PageHeaders01 {}
    }
}

fn pricing_01() -> Element {
    rsx! {
        Pricing01 {}
    }
}

fn pricing_02() -> Element {
    rsx! {
        Pricing02 {}
    }
}

fn pricing_03() -> Element {
    rsx! {
        Pricing03 {}
    }
}

fn pricing_04() -> Element {
    rsx! {
        Pricing04 {}
    }
}

fn pricing_05() -> Element {
    rsx! {
        Pricing05 {}
    }
}

fn pricing_06() -> Element {
    rsx! {
        Pricing06 {}
    }
}

fn search_01() -> Element {
    rsx! {
        Search01 {}
    }
}

fn settings_01() -> Element {
    rsx! {
        Settings01 {}
    }
}

fn settings_02() -> Element {
    rsx! {
        Settings02 {}
    }
}

fn settings_03() -> Element {
    rsx! {
        Settings03 {}
    }
}

fn settings_04() -> Element {
    rsx! {
        Settings04 {}
    }
}

fn settings_05() -> Element {
    rsx! {
        Settings05 {}
    }
}

fn settings_06() -> Element {
    rsx! {
        Settings06 {}
    }
}

fn settings_07() -> Element {
    rsx! {
        Settings07 {}
    }
}

fn stats_01() -> Element {
    rsx! {
        Stats01 {}
    }
}

fn stats_02() -> Element {
    rsx! {
        Stats02 {}
    }
}

fn task_detail_01() -> Element {
    rsx! {
        TaskDetail01 {}
    }
}

fn task_detail_02() -> Element {
    rsx! {
        TaskDetail02 {}
    }
}

fn task_detail_03() -> Element {
    rsx! {
        TaskDetail03 {}
    }
}

fn task_detail_04() -> Element {
    rsx! {
        TaskDetail04 {}
    }
}

fn task_lists_01() -> Element {
    rsx! {
        TaskLists01 {}
    }
}

fn task_lists_02() -> Element {
    rsx! {
        TaskLists02 {}
    }
}

fn team_01() -> Element {
    rsx! {
        Team01 {}
    }
}

fn team_02() -> Element {
    rsx! {
        Team02 {}
    }
}

fn team_03() -> Element {
    rsx! {
        Team03 {}
    }
}

fn team_04() -> Element {
    rsx! {
        Team04 {}
    }
}

fn team_sections_01() -> Element {
    rsx! {
        TeamSections01 {}
    }
}

fn team_sections_02() -> Element {
    rsx! {
        TeamSections02 {}
    }
}

fn team_sections_03() -> Element {
    rsx! {
        TeamSections03 {}
    }
}

fn testimonials_01() -> Element {
    rsx! {
        Testimonials01 {}
    }
}

fn testimonials_02() -> Element {
    rsx! {
        Testimonials02 {}
    }
}

fn testimonials_03() -> Element {
    rsx! {
        Testimonials03 {}
    }
}

fn testimonials_04() -> Element {
    rsx! {
        Testimonials04 {}
    }
}

fn testimonials_05() -> Element {
    rsx! {
        Testimonials05 {}
    }
}

fn workflows_01() -> Element {
    rsx! {
        Workflows01 {}
    }
}

fn workflows_02() -> Element {
    rsx! {
        Workflows02 {}
    }
}

fn application_07() -> Element {
    rsx! {
        Application07 {}
    }
}

fn application_06() -> Element {
    rsx! {
        Application06 {}
    }
}

fn application_10() -> Element {
    rsx! {
        Application10 {}
    }
}

fn application_12() -> Element {
    rsx! {
        Application12 {}
    }
}

fn application_13() -> Element {
    rsx! {
        Application13 {}
    }
}

fn application_04() -> Element {
    rsx! {
        Application04 {}
    }
}

fn marketing_04() -> Element {
    rsx! {
        Marketing04 {}
    }
}

fn application_05() -> Element {
    rsx! {
        Application05 {}
    }
}

fn application_08() -> Element {
    rsx! {
        Application08 {}
    }
}

fn marketing_05() -> Element {
    rsx! {
        Marketing05 {}
    }
}

fn application_09() -> Element {
    rsx! {
        Application09 {}
    }
}

fn application_15() -> Element {
    rsx! {
        Application15 {}
    }
}

fn application_16() -> Element {
    rsx! {
        Application16 {}
    }
}

fn application_02() -> Element {
    rsx! {
        Application02 {}
    }
}

fn marketing_06() -> Element {
    rsx! {
        Marketing06 {}
    }
}

fn application_11() -> Element {
    rsx! {
        Application11 {}
    }
}

fn marketing_07() -> Element {
    rsx! {
        Marketing07 {}
    }
}

fn marketing_03() -> Element {
    rsx! {
        Marketing03 {}
    }
}

fn application_03() -> Element {
    rsx! {
        Application03 {}
    }
}

fn application_01() -> Element {
    rsx! {
        Application01 {}
    }
}

fn application_14() -> Element {
    rsx! {
        Application14 {}
    }
}
