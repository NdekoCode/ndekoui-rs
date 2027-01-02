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
    ]);
}
