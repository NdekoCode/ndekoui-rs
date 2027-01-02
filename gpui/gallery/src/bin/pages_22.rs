use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::templates_agent_operations::PAGES,
        catalogue::templates_agent_workspaces::PAGES,
        catalogue::templates_apps::PAGES,
        catalogue::templates_auth::PAGES,
        catalogue::templates_auth_flows::PAGES,
        catalogue::templates_changelog::PAGES,
        catalogue::templates_chat::PAGES,
        catalogue::templates_contact::PAGES,
        catalogue::templates_dashboards::PAGES,
        catalogue::templates_docs::PAGES,
        catalogue::templates_inbox::PAGES,
        catalogue::templates_landing_pages::PAGES,
        catalogue::templates_pricing::PAGES,
        catalogue::templates_settings::PAGES,
        catalogue::templates_team_workspace::PAGES,
        catalogue::templates_workflow_builder::PAGES,
        catalogue::text_effect::PAGES,
    ]);
}
