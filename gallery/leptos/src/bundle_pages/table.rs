use leptos::prelude::*;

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
use crate::components::blocks::ai_studio_block_01::AiStudioBlock01;
use crate::components::blocks::ai_studio_block_02::AiStudioBlock02;
use crate::components::blocks::ai_studio_block_03::AiStudioBlock03;
use crate::components::blocks::ai_studio_block_04::AiStudioBlock04;
use crate::components::blocks::app_shells_01::AppShells01;
use crate::components::blocks::app_shells_02::AppShells02;
use crate::components::blocks::app_shells_03::AppShells03;
use crate::components::blocks::app_shells_04::AppShells04;
use crate::components::blocks::app_shells_05::AppShells05;
use crate::components::blocks::app_shells_06::AppShells06;
use crate::components::blocks::app_shells_07::AppShells07;
use crate::components::blocks::app_shells_08::AppShells08;
use crate::components::blocks::app_shells_09::AppShells09;
use crate::components::blocks::auth_01::Auth01;
use crate::components::blocks::auth_02::Auth02;
use crate::components::blocks::auth_03::Auth03;
use crate::components::blocks::auth_04::Auth04;
use crate::components::blocks::auth_05::Auth05;
use crate::components::blocks::auth_06::Auth06;
use crate::components::blocks::auth_07::Auth07;
use crate::components::blocks::auth_08::Auth08;
use crate::components::blocks::auth_09::Auth09;
use crate::components::blocks::auth_10::Auth10;
use crate::components::blocks::auth_11::Auth11;
use crate::components::blocks::auth_12::Auth12;
use crate::components::blocks::auth_13::Auth13;
use crate::components::blocks::auth_14::Auth14;
use crate::components::blocks::auth_15::Auth15;
use crate::components::blocks::auth_16::Auth16;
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
use crate::components::blocks::crypto_block_01::CryptoBlock01;
use crate::components::blocks::crypto_block_02::CryptoBlock02;
use crate::components::blocks::crypto_block_03::CryptoBlock03;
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
use crate::components::blocks::settings_08::Settings08;
use crate::components::blocks::settings_09::Settings09;
use crate::components::blocks::settings_10::Settings10;
use crate::components::blocks::settings_11::Settings11;
use crate::components::blocks::settings_12::Settings12;
use crate::components::blocks::settings_13::Settings13;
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
use crate::components::blocks::trading_block_01::TradingBlock01;
use crate::components::blocks::trading_block_02::TradingBlock02;
use crate::components::blocks::trading_block_03::TradingBlock03;
use crate::components::blocks::trading_block_04::TradingBlock04;
use crate::components::blocks::workflows_01::Workflows01;
use crate::components::blocks::workflows_02::Workflows02;
use crate::components::templates::app_01::App01;
use crate::components::templates::app_02::App02;
use crate::components::templates::app_03::App03;
use crate::components::templates::app_04::App04;
use crate::components::templates::app_05::App05;
use crate::components::templates::app_06::App06;
use crate::components::templates::app_07::App07;
use crate::components::templates::app_08::App08;
use crate::components::templates::app_09::App09;
use crate::components::templates::app_10::App10;
use crate::components::templates::app_11::App11;
use crate::components::templates::app_12::App12;
use crate::components::templates::app_13::App13;
use crate::components::templates::app_14::App14;
use crate::components::templates::app_15::App15;
use crate::components::templates::app_16::App16;
use crate::components::templates::app_17::App17;
use crate::components::templates::app_18::App18;
use crate::components::templates::app_19::App19;
use crate::components::templates::app_20::App20;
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
use crate::components::templates::auth_flow_01::AuthFlow01;
use crate::components::templates::auth_flow_02::AuthFlow02;
use crate::components::templates::auth_flow_03::AuthFlow03;
use crate::components::templates::auth_flow_04::AuthFlow04;
use crate::components::templates::marketing_03::Marketing03;
use crate::components::templates::marketing_04::Marketing04;
use crate::components::templates::marketing_05::Marketing05;
use crate::components::templates::marketing_06::Marketing06;
use crate::components::templates::marketing_07::Marketing07;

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
        group: "app-shells",
        name: "app-shells-04",
        title: "Rail with a second panel",
        demo: app_shells_04,
    },
    BundlePage {
        kind: "blocks",
        group: "app-shells",
        name: "app-shells-05",
        title: "Inset page with command search",
        demo: app_shells_05,
    },
    BundlePage {
        kind: "blocks",
        group: "app-shells",
        name: "app-shells-06",
        title: "Two sidebars with an inspector",
        demo: app_shells_06,
    },
    BundlePage {
        kind: "blocks",
        group: "app-shells",
        name: "app-shells-07",
        title: "Floating sidebar over a map",
        demo: app_shells_07,
    },
    BundlePage {
        kind: "blocks",
        group: "app-shells",
        name: "app-shells-08",
        title: "Top bar and workspace switcher",
        demo: app_shells_08,
    },
    BundlePage {
        kind: "blocks",
        group: "app-shells",
        name: "app-shells-09",
        title: "Guide with sections",
        demo: app_shells_09,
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
        group: "auth",
        name: "auth-05",
        title: "Sign in beside a preview",
        demo: auth_05,
    },
    BundlePage {
        kind: "blocks",
        group: "auth",
        name: "auth-06",
        title: "Sign up with live workspace",
        demo: auth_06,
    },
    BundlePage {
        kind: "blocks",
        group: "auth",
        name: "auth-07",
        title: "Email first card",
        demo: auth_07,
    },
    BundlePage {
        kind: "blocks",
        group: "auth",
        name: "auth-08",
        title: "Role choice sign up",
        demo: auth_08,
    },
    BundlePage {
        kind: "blocks",
        group: "auth",
        name: "auth-09",
        title: "Four-step sign up",
        demo: auth_09,
    },
    BundlePage {
        kind: "blocks",
        group: "auth",
        name: "auth-10",
        title: "Password reset journey",
        demo: auth_10,
    },
    BundlePage {
        kind: "blocks",
        group: "auth",
        name: "auth-11",
        title: "Organisation details",
        demo: auth_11,
    },
    BundlePage {
        kind: "blocks",
        group: "auth",
        name: "auth-12",
        title: "Waitlist page",
        demo: auth_12,
    },
    BundlePage {
        kind: "blocks",
        group: "auth",
        name: "auth-13",
        title: "Single sign-on by domain",
        demo: auth_13,
    },
    BundlePage {
        kind: "blocks",
        group: "auth",
        name: "auth-14",
        title: "Two-step sign-in setup",
        demo: auth_14,
    },
    BundlePage {
        kind: "blocks",
        group: "auth",
        name: "auth-15",
        title: "Sign in on three phones",
        demo: auth_15,
    },
    BundlePage {
        kind: "blocks",
        group: "auth",
        name: "auth-16",
        title: "Television sign in",
        demo: auth_16,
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
        group: "settings",
        name: "settings-08",
        title: "Profile and picture",
        demo: settings_08,
    },
    BundlePage {
        kind: "blocks",
        group: "settings",
        name: "settings-09",
        title: "Organization and danger zone",
        demo: settings_09,
    },
    BundlePage {
        kind: "blocks",
        group: "settings",
        name: "settings-10",
        title: "Members and invitations",
        demo: settings_10,
    },
    BundlePage {
        kind: "blocks",
        group: "settings",
        name: "settings-11",
        title: "Notifications matrix",
        demo: settings_11,
    },
    BundlePage {
        kind: "blocks",
        group: "settings",
        name: "settings-12",
        title: "Plan, seats and invoices",
        demo: settings_12,
    },
    BundlePage {
        kind: "blocks",
        group: "settings",
        name: "settings-13",
        title: "Integrations and connected accounts",
        demo: settings_13,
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
    BundlePage {
        kind: "blocks",
        group: "ai-studio",
        name: "ai-studio-block-01",
        title: "Playground page",
        demo: ai_studio_block_01,
    },
    BundlePage {
        kind: "blocks",
        group: "ai-studio",
        name: "ai-studio-block-02",
        title: "Evaluation dashboard",
        demo: ai_studio_block_02,
    },
    BundlePage {
        kind: "blocks",
        group: "ai-studio",
        name: "ai-studio-block-03",
        title: "Image studio",
        demo: ai_studio_block_03,
    },
    BundlePage {
        kind: "blocks",
        group: "ai-studio",
        name: "ai-studio-block-04",
        title: "Knowledge base manager",
        demo: ai_studio_block_04,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-01",
        title: "Music player",
        demo: app_01,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-02",
        title: "Notes and checklists",
        demo: app_02,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-03",
        title: "Meeting recorder",
        demo: app_03,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-04",
        title: "Team chat",
        demo: app_04,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-05",
        title: "Calendar and agenda",
        demo: app_05,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-06",
        title: "Design studio",
        demo: app_06,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-07",
        title: "File manager",
        demo: app_07,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-08",
        title: "Trading terminal",
        demo: app_08,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-09",
        title: "Crypto wallet",
        demo: app_09,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-10",
        title: "Project chat with canvas",
        demo: app_10,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-11",
        title: "Image studio",
        demo: app_11,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-12",
        title: "Personal finance",
        demo: app_12,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-13",
        title: "Fleet operations",
        demo: app_13,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-14",
        title: "Shop admin",
        demo: app_14,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-15",
        title: "Virtual office",
        demo: app_15,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-16",
        title: "Avatar studio",
        demo: app_16,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-17",
        title: "Payments console",
        demo: app_17,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-18",
        title: "Video course",
        demo: app_18,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-19",
        title: "Assistant task desk",
        demo: app_19,
    },
    BundlePage {
        kind: "templates",
        group: "apps",
        name: "app-20",
        title: "Habit journal",
        demo: app_20,
    },
    BundlePage {
        kind: "templates",
        group: "auth-flows",
        name: "auth-flow-01",
        title: "Complete split sign in",
        demo: auth_flow_01,
    },
    BundlePage {
        kind: "templates",
        group: "auth-flows",
        name: "auth-flow-02",
        title: "Passkey first card",
        demo: auth_flow_02,
    },
    BundlePage {
        kind: "templates",
        group: "auth-flows",
        name: "auth-flow-03",
        title: "Organisation onboarding",
        demo: auth_flow_03,
    },
    BundlePage {
        kind: "templates",
        group: "auth-flows",
        name: "auth-flow-04",
        title: "Account and organisation settings",
        demo: auth_flow_04,
    },
    BundlePage {
        kind: "blocks",
        group: "crypto",
        name: "crypto-block-01",
        title: "Wallet home",
        demo: crypto_block_01,
    },
    BundlePage {
        kind: "blocks",
        group: "crypto",
        name: "crypto-block-02",
        title: "Swap page",
        demo: crypto_block_02,
    },
    BundlePage {
        kind: "blocks",
        group: "crypto",
        name: "crypto-block-03",
        title: "Transaction detail",
        demo: crypto_block_03,
    },
    BundlePage {
        kind: "blocks",
        group: "trading",
        name: "trading-block-01",
        title: "Trading desk",
        demo: trading_block_01,
    },
    BundlePage {
        kind: "blocks",
        group: "trading",
        name: "trading-block-02",
        title: "Portfolio overview",
        demo: trading_block_02,
    },
    BundlePage {
        kind: "blocks",
        group: "trading",
        name: "trading-block-03",
        title: "Symbol page",
        demo: trading_block_03,
    },
    BundlePage {
        kind: "blocks",
        group: "trading",
        name: "trading-block-04",
        title: "Mobile order flow",
        demo: trading_block_04,
    },
];

fn agent_chat_01() -> AnyView {
    view! { <AgentChat01 /> }.into_any()
}

fn agent_chat_02() -> AnyView {
    view! { <AgentChat02 /> }.into_any()
}

fn agent_chat_03() -> AnyView {
    view! { <AgentChat03 /> }.into_any()
}

fn agent_chat_04() -> AnyView {
    view! { <AgentChat04 /> }.into_any()
}

fn agent_ops_01() -> AnyView {
    view! { <AgentOps01 /> }.into_any()
}

fn agent_ops_02() -> AnyView {
    view! { <AgentOps02 /> }.into_any()
}

fn agent_ops_03() -> AnyView {
    view! { <AgentOps03 /> }.into_any()
}

fn agent_ops_04() -> AnyView {
    view! { <AgentOps04 /> }.into_any()
}

fn agent_ops_05() -> AnyView {
    view! { <AgentOps05 /> }.into_any()
}

fn agent_ops_06() -> AnyView {
    view! { <AgentOps06 /> }.into_any()
}

fn agent_ops_07() -> AnyView {
    view! { <AgentOps07 /> }.into_any()
}

fn agent_ops_08() -> AnyView {
    view! { <AgentOps08 /> }.into_any()
}

fn agent_ops_09() -> AnyView {
    view! { <AgentOps09 /> }.into_any()
}

fn agent_review_01() -> AnyView {
    view! { <AgentReview01 /> }.into_any()
}

fn agent_review_02() -> AnyView {
    view! { <AgentReview02 /> }.into_any()
}

fn agent_review_03() -> AnyView {
    view! { <AgentReview03 /> }.into_any()
}

fn agent_review_04() -> AnyView {
    view! { <AgentReview04 /> }.into_any()
}

fn agent_review_05() -> AnyView {
    view! { <AgentReview05 /> }.into_any()
}

fn ai_data_01() -> AnyView {
    view! { <AiData01 /> }.into_any()
}

fn ai_data_02() -> AnyView {
    view! { <AiData02 /> }.into_any()
}

fn ai_data_03() -> AnyView {
    view! { <AiData03 /> }.into_any()
}

fn ai_product_01() -> AnyView {
    view! { <AiProduct01 /> }.into_any()
}

fn ai_product_02() -> AnyView {
    view! { <AiProduct02 /> }.into_any()
}

fn ai_product_03() -> AnyView {
    view! { <AiProduct03 /> }.into_any()
}

fn ai_product_04() -> AnyView {
    view! { <AiProduct04 /> }.into_any()
}

fn ai_product_05() -> AnyView {
    view! { <AiProduct05 /> }.into_any()
}

fn ai_product_06() -> AnyView {
    view! { <AiProduct06 /> }.into_any()
}

fn ai_product_07() -> AnyView {
    view! { <AiProduct07 /> }.into_any()
}

fn app_shells_01() -> AnyView {
    view! { <AppShells01 /> }.into_any()
}

fn app_shells_02() -> AnyView {
    view! { <AppShells02 /> }.into_any()
}

fn app_shells_03() -> AnyView {
    view! { <AppShells03 /> }.into_any()
}

fn auth_01() -> AnyView {
    view! { <Auth01 /> }.into_any()
}

fn auth_02() -> AnyView {
    view! { <Auth02 /> }.into_any()
}

fn auth_03() -> AnyView {
    view! { <Auth03 /> }.into_any()
}

fn auth_04() -> AnyView {
    view! { <Auth04 /> }.into_any()
}

fn automations_01() -> AnyView {
    view! { <Automations01 /> }.into_any()
}

fn billing_01() -> AnyView {
    view! { <Billing01 /> }.into_any()
}

fn blog_01() -> AnyView {
    view! { <Blog01 /> }.into_any()
}

fn blog_02() -> AnyView {
    view! { <Blog02 /> }.into_any()
}

fn boards_01() -> AnyView {
    view! { <Boards01 /> }.into_any()
}

fn boards_02() -> AnyView {
    view! { <Boards02 /> }.into_any()
}

fn boards_03() -> AnyView {
    view! { <Boards03 /> }.into_any()
}

fn calendars_01() -> AnyView {
    view! { <Calendars01 /> }.into_any()
}

fn changelog_01() -> AnyView {
    view! { <Changelog01 /> }.into_any()
}

fn changelog_02() -> AnyView {
    view! { <Changelog02 /> }.into_any()
}

fn changelog_03() -> AnyView {
    view! { <Changelog03 /> }.into_any()
}

fn chat_01() -> AnyView {
    view! { <Chat01 /> }.into_any()
}

fn chat_02() -> AnyView {
    view! { <Chat02 /> }.into_any()
}

fn chat_03() -> AnyView {
    view! { <Chat03 /> }.into_any()
}

fn contact_01() -> AnyView {
    view! { <Contact01 /> }.into_any()
}

fn ctas_01() -> AnyView {
    view! { <Ctas01 /> }.into_any()
}

fn ctas_02() -> AnyView {
    view! { <Ctas02 /> }.into_any()
}

fn ctas_03() -> AnyView {
    view! { <Ctas03 /> }.into_any()
}

fn dashboards_01() -> AnyView {
    view! { <Dashboards01 /> }.into_any()
}

fn dashboards_02() -> AnyView {
    view! { <Dashboards02 /> }.into_any()
}

fn dashboards_03() -> AnyView {
    view! { <Dashboards03 /> }.into_any()
}

fn dashboards_04() -> AnyView {
    view! { <Dashboards04 /> }.into_any()
}

fn docs_01() -> AnyView {
    view! { <Docs01 /> }.into_any()
}

fn empty_states_01() -> AnyView {
    view! { <EmptyStates01 /> }.into_any()
}

fn empty_states_02() -> AnyView {
    view! { <EmptyStates02 /> }.into_any()
}

fn empty_states_03() -> AnyView {
    view! { <EmptyStates03 /> }.into_any()
}

fn empty_states_04() -> AnyView {
    view! { <EmptyStates04 /> }.into_any()
}

fn error_pages_01() -> AnyView {
    view! { <ErrorPages01 /> }.into_any()
}

fn error_pages_02() -> AnyView {
    view! { <ErrorPages02 /> }.into_any()
}

fn error_pages_03() -> AnyView {
    view! { <ErrorPages03 /> }.into_any()
}

fn faqs_01() -> AnyView {
    view! { <Faqs01 /> }.into_any()
}

fn faqs_02() -> AnyView {
    view! { <Faqs02 /> }.into_any()
}

fn faqs_03() -> AnyView {
    view! { <Faqs03 /> }.into_any()
}

fn features_01() -> AnyView {
    view! { <Features01 /> }.into_any()
}

fn features_02() -> AnyView {
    view! { <Features02 /> }.into_any()
}

fn features_03() -> AnyView {
    view! { <Features03 /> }.into_any()
}

fn features_04() -> AnyView {
    view! { <Features04 /> }.into_any()
}

fn features_05() -> AnyView {
    view! { <Features05 /> }.into_any()
}

fn filters_01() -> AnyView {
    view! { <Filters01 /> }.into_any()
}

fn footers_01() -> AnyView {
    view! { <Footers01 /> }.into_any()
}

fn footers_02() -> AnyView {
    view! { <Footers02 /> }.into_any()
}

fn footers_03() -> AnyView {
    view! { <Footers03 /> }.into_any()
}

fn footers_04() -> AnyView {
    view! { <Footers04 /> }.into_any()
}

fn footers_05() -> AnyView {
    view! { <Footers05 /> }.into_any()
}

fn headers_01() -> AnyView {
    view! { <Headers01 /> }.into_any()
}

fn headers_02() -> AnyView {
    view! { <Headers02 /> }.into_any()
}

fn help_center_01() -> AnyView {
    view! { <HelpCenter01 /> }.into_any()
}

fn help_center_02() -> AnyView {
    view! { <HelpCenter02 /> }.into_any()
}

fn heroes_01() -> AnyView {
    view! { <Heroes01 /> }.into_any()
}

fn heroes_02() -> AnyView {
    view! { <Heroes02 /> }.into_any()
}

fn heroes_03() -> AnyView {
    view! { <Heroes03 /> }.into_any()
}

fn heroes_04() -> AnyView {
    view! { <Heroes04 /> }.into_any()
}

fn heroes_05() -> AnyView {
    view! { <Heroes05 /> }.into_any()
}

fn heroes_06() -> AnyView {
    view! { <Heroes06 /> }.into_any()
}

fn heroes_07() -> AnyView {
    view! { <Heroes07 /> }.into_any()
}

fn heroes_08() -> AnyView {
    view! { <Heroes08 /> }.into_any()
}

fn heroes_09() -> AnyView {
    view! { <Heroes09 /> }.into_any()
}

fn heroes_10() -> AnyView {
    view! { <Heroes10 /> }.into_any()
}

fn heroes_11() -> AnyView {
    view! { <Heroes11 /> }.into_any()
}

fn heroes_12() -> AnyView {
    view! { <Heroes12 /> }.into_any()
}

fn heroes_13() -> AnyView {
    view! { <Heroes13 /> }.into_any()
}

fn integrations_01() -> AnyView {
    view! { <Integrations01 /> }.into_any()
}

fn integrations_02() -> AnyView {
    view! { <Integrations02 /> }.into_any()
}

fn integrations_03() -> AnyView {
    view! { <Integrations03 /> }.into_any()
}

fn integrations_04() -> AnyView {
    view! { <Integrations04 /> }.into_any()
}

fn legal_01() -> AnyView {
    view! { <Legal01 /> }.into_any()
}

fn legal_02() -> AnyView {
    view! { <Legal02 /> }.into_any()
}

fn logo_clouds_01() -> AnyView {
    view! { <LogoClouds01 /> }.into_any()
}

fn logo_clouds_02() -> AnyView {
    view! { <LogoClouds02 /> }.into_any()
}

fn maps_01() -> AnyView {
    view! { <Maps01 /> }.into_any()
}

fn maps_02() -> AnyView {
    view! { <Maps02 /> }.into_any()
}

fn notifications_01() -> AnyView {
    view! { <Notifications01 /> }.into_any()
}

fn notifications_02() -> AnyView {
    view! { <Notifications02 /> }.into_any()
}

fn notifications_03() -> AnyView {
    view! { <Notifications03 /> }.into_any()
}

fn notifications_04() -> AnyView {
    view! { <Notifications04 /> }.into_any()
}

fn onboarding_01() -> AnyView {
    view! { <Onboarding01 /> }.into_any()
}

fn onboarding_02() -> AnyView {
    view! { <Onboarding02 /> }.into_any()
}

fn onboarding_03() -> AnyView {
    view! { <Onboarding03 /> }.into_any()
}

fn page_headers_01() -> AnyView {
    view! { <PageHeaders01 /> }.into_any()
}

fn pricing_01() -> AnyView {
    view! { <Pricing01 /> }.into_any()
}

fn pricing_02() -> AnyView {
    view! { <Pricing02 /> }.into_any()
}

fn pricing_03() -> AnyView {
    view! { <Pricing03 /> }.into_any()
}

fn pricing_04() -> AnyView {
    view! { <Pricing04 /> }.into_any()
}

fn pricing_05() -> AnyView {
    view! { <Pricing05 /> }.into_any()
}

fn pricing_06() -> AnyView {
    view! { <Pricing06 /> }.into_any()
}

fn search_01() -> AnyView {
    view! { <Search01 /> }.into_any()
}

fn settings_01() -> AnyView {
    view! { <Settings01 /> }.into_any()
}

fn settings_02() -> AnyView {
    view! { <Settings02 /> }.into_any()
}

fn settings_03() -> AnyView {
    view! { <Settings03 /> }.into_any()
}

fn settings_04() -> AnyView {
    view! { <Settings04 /> }.into_any()
}

fn settings_05() -> AnyView {
    view! { <Settings05 /> }.into_any()
}

fn settings_06() -> AnyView {
    view! { <Settings06 /> }.into_any()
}

fn settings_07() -> AnyView {
    view! { <Settings07 /> }.into_any()
}

fn stats_01() -> AnyView {
    view! { <Stats01 /> }.into_any()
}

fn stats_02() -> AnyView {
    view! { <Stats02 /> }.into_any()
}

fn task_detail_01() -> AnyView {
    view! { <TaskDetail01 /> }.into_any()
}

fn task_detail_02() -> AnyView {
    view! { <TaskDetail02 /> }.into_any()
}

fn task_detail_03() -> AnyView {
    view! { <TaskDetail03 /> }.into_any()
}

fn task_detail_04() -> AnyView {
    view! { <TaskDetail04 /> }.into_any()
}

fn task_lists_01() -> AnyView {
    view! { <TaskLists01 /> }.into_any()
}

fn task_lists_02() -> AnyView {
    view! { <TaskLists02 /> }.into_any()
}

fn team_01() -> AnyView {
    view! { <Team01 /> }.into_any()
}

fn team_02() -> AnyView {
    view! { <Team02 /> }.into_any()
}

fn team_03() -> AnyView {
    view! { <Team03 /> }.into_any()
}

fn team_04() -> AnyView {
    view! { <Team04 /> }.into_any()
}

fn team_sections_01() -> AnyView {
    view! { <TeamSections01 /> }.into_any()
}

fn team_sections_02() -> AnyView {
    view! { <TeamSections02 /> }.into_any()
}

fn team_sections_03() -> AnyView {
    view! { <TeamSections03 /> }.into_any()
}

fn testimonials_01() -> AnyView {
    view! { <Testimonials01 /> }.into_any()
}

fn testimonials_02() -> AnyView {
    view! { <Testimonials02 /> }.into_any()
}

fn testimonials_03() -> AnyView {
    view! { <Testimonials03 /> }.into_any()
}

fn testimonials_04() -> AnyView {
    view! { <Testimonials04 /> }.into_any()
}

fn testimonials_05() -> AnyView {
    view! { <Testimonials05 /> }.into_any()
}

fn workflows_01() -> AnyView {
    view! { <Workflows01 /> }.into_any()
}

fn workflows_02() -> AnyView {
    view! { <Workflows02 /> }.into_any()
}

fn application_07() -> AnyView {
    view! { <Application07 /> }.into_any()
}

fn application_06() -> AnyView {
    view! { <Application06 /> }.into_any()
}

fn application_10() -> AnyView {
    view! { <Application10 /> }.into_any()
}

fn application_12() -> AnyView {
    view! { <Application12 /> }.into_any()
}

fn application_13() -> AnyView {
    view! { <Application13 /> }.into_any()
}

fn application_04() -> AnyView {
    view! { <Application04 /> }.into_any()
}

fn marketing_04() -> AnyView {
    view! { <Marketing04 /> }.into_any()
}

fn application_05() -> AnyView {
    view! { <Application05 /> }.into_any()
}

fn application_08() -> AnyView {
    view! { <Application08 /> }.into_any()
}

fn marketing_05() -> AnyView {
    view! { <Marketing05 /> }.into_any()
}

fn application_09() -> AnyView {
    view! { <Application09 /> }.into_any()
}

fn application_15() -> AnyView {
    view! { <Application15 /> }.into_any()
}

fn application_16() -> AnyView {
    view! { <Application16 /> }.into_any()
}

fn application_02() -> AnyView {
    view! { <Application02 /> }.into_any()
}

fn marketing_06() -> AnyView {
    view! { <Marketing06 /> }.into_any()
}

fn application_11() -> AnyView {
    view! { <Application11 /> }.into_any()
}

fn marketing_07() -> AnyView {
    view! { <Marketing07 /> }.into_any()
}

fn marketing_03() -> AnyView {
    view! { <Marketing03 /> }.into_any()
}

fn application_03() -> AnyView {
    view! { <Application03 /> }.into_any()
}

fn application_01() -> AnyView {
    view! { <Application01 /> }.into_any()
}

fn application_14() -> AnyView {
    view! { <Application14 /> }.into_any()
}

fn ai_studio_block_01() -> AnyView {
    view! { <AiStudioBlock01 /> }.into_any()
}

fn ai_studio_block_02() -> AnyView {
    view! { <AiStudioBlock02 /> }.into_any()
}

fn ai_studio_block_03() -> AnyView {
    view! { <AiStudioBlock03 /> }.into_any()
}

fn ai_studio_block_04() -> AnyView {
    view! { <AiStudioBlock04 /> }.into_any()
}

fn app_shells_04() -> AnyView {
    view! { <AppShells04 /> }.into_any()
}

fn app_shells_05() -> AnyView {
    view! { <AppShells05 /> }.into_any()
}

fn app_shells_06() -> AnyView {
    view! { <AppShells06 /> }.into_any()
}

fn app_shells_07() -> AnyView {
    view! { <AppShells07 /> }.into_any()
}

fn app_shells_08() -> AnyView {
    view! { <AppShells08 /> }.into_any()
}

fn app_shells_09() -> AnyView {
    view! { <AppShells09 /> }.into_any()
}

fn app_01() -> AnyView {
    view! { <App01 /> }.into_any()
}

fn app_02() -> AnyView {
    view! { <App02 /> }.into_any()
}

fn app_03() -> AnyView {
    view! { <App03 /> }.into_any()
}

fn app_04() -> AnyView {
    view! { <App04 /> }.into_any()
}

fn app_05() -> AnyView {
    view! { <App05 /> }.into_any()
}

fn app_06() -> AnyView {
    view! { <App06 /> }.into_any()
}

fn app_07() -> AnyView {
    view! { <App07 /> }.into_any()
}

fn app_08() -> AnyView {
    view! { <App08 /> }.into_any()
}

fn app_09() -> AnyView {
    view! { <App09 /> }.into_any()
}

fn app_10() -> AnyView {
    view! { <App10 /> }.into_any()
}

fn app_11() -> AnyView {
    view! { <App11 /> }.into_any()
}

fn app_12() -> AnyView {
    view! { <App12 /> }.into_any()
}

fn app_13() -> AnyView {
    view! { <App13 /> }.into_any()
}

fn app_14() -> AnyView {
    view! { <App14 /> }.into_any()
}

fn app_15() -> AnyView {
    view! { <App15 /> }.into_any()
}

fn app_16() -> AnyView {
    view! { <App16 /> }.into_any()
}

fn app_17() -> AnyView {
    view! { <App17 /> }.into_any()
}

fn app_18() -> AnyView {
    view! { <App18 /> }.into_any()
}

fn app_19() -> AnyView {
    view! { <App19 /> }.into_any()
}

fn app_20() -> AnyView {
    view! { <App20 /> }.into_any()
}

fn auth_05() -> AnyView {
    view! { <Auth05 /> }.into_any()
}

fn auth_06() -> AnyView {
    view! { <Auth06 /> }.into_any()
}

fn auth_07() -> AnyView {
    view! { <Auth07 /> }.into_any()
}

fn auth_08() -> AnyView {
    view! { <Auth08 /> }.into_any()
}

fn auth_09() -> AnyView {
    view! { <Auth09 /> }.into_any()
}

fn auth_10() -> AnyView {
    view! { <Auth10 /> }.into_any()
}

fn auth_11() -> AnyView {
    view! { <Auth11 /> }.into_any()
}

fn auth_12() -> AnyView {
    view! { <Auth12 /> }.into_any()
}

fn auth_13() -> AnyView {
    view! { <Auth13 /> }.into_any()
}

fn auth_14() -> AnyView {
    view! { <Auth14 /> }.into_any()
}

fn auth_15() -> AnyView {
    view! { <Auth15 /> }.into_any()
}

fn auth_16() -> AnyView {
    view! { <Auth16 /> }.into_any()
}

fn auth_flow_01() -> AnyView {
    view! { <AuthFlow01 /> }.into_any()
}

fn auth_flow_02() -> AnyView {
    view! { <AuthFlow02 /> }.into_any()
}

fn auth_flow_03() -> AnyView {
    view! { <AuthFlow03 /> }.into_any()
}

fn auth_flow_04() -> AnyView {
    view! { <AuthFlow04 /> }.into_any()
}

fn crypto_block_01() -> AnyView {
    view! { <CryptoBlock01 /> }.into_any()
}

fn crypto_block_02() -> AnyView {
    view! { <CryptoBlock02 /> }.into_any()
}

fn crypto_block_03() -> AnyView {
    view! { <CryptoBlock03 /> }.into_any()
}

fn settings_08() -> AnyView {
    view! { <Settings08 /> }.into_any()
}

fn settings_09() -> AnyView {
    view! { <Settings09 /> }.into_any()
}

fn settings_10() -> AnyView {
    view! { <Settings10 /> }.into_any()
}

fn settings_11() -> AnyView {
    view! { <Settings11 /> }.into_any()
}

fn settings_12() -> AnyView {
    view! { <Settings12 /> }.into_any()
}

fn settings_13() -> AnyView {
    view! { <Settings13 /> }.into_any()
}

fn trading_block_01() -> AnyView {
    view! { <TradingBlock01 /> }.into_any()
}

fn trading_block_02() -> AnyView {
    view! { <TradingBlock02 /> }.into_any()
}

fn trading_block_03() -> AnyView {
    view! { <TradingBlock03 /> }.into_any()
}

fn trading_block_04() -> AnyView {
    view! { <TradingBlock04 /> }.into_any()
}
