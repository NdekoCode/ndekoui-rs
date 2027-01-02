use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::blocks_agent_chat::PAGES,
        catalogue::blocks_agent_ops::PAGES,
        catalogue::blocks_agent_review::PAGES,
        catalogue::blocks_ai_data::PAGES,
        catalogue::blocks_ai_product::PAGES,
        catalogue::blocks_ai_studio::PAGES,
        catalogue::blocks_app_shells::PAGES,
        catalogue::blocks_auth::PAGES,
        catalogue::blocks_automations::PAGES,
        catalogue::blocks_billing::PAGES,
        catalogue::blocks_blog::PAGES,
        catalogue::blocks_boards::PAGES,
        catalogue::blocks_calendars::PAGES,
        catalogue::blocks_changelog::PAGES,
    ]);
}
