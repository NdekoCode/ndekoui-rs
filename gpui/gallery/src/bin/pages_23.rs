use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::templates_dashboards::PAGES,
        catalogue::templates_docs::PAGES,
        catalogue::templates_inbox::PAGES,
        catalogue::templates_landing_pages::PAGES,
        catalogue::templates_pricing::PAGES,
        catalogue::templates_settings::PAGES,
        catalogue::templates_team_workspace::PAGES,
        catalogue::templates_workflow_builder::PAGES,
        catalogue::text_effect::PAGES,
        catalogue::textarea::PAGES,
        catalogue::time_picker::PAGES,
        catalogue::timeline::PAGES,
    ]);
}
