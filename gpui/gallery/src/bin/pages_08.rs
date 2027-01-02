use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::blocks_page_headers::PAGES,
        catalogue::blocks_pricing::PAGES,
        catalogue::blocks_search::PAGES,
        catalogue::blocks_settings::PAGES,
        catalogue::blocks_stats::PAGES,
        catalogue::blocks_task_detail::PAGES,
        catalogue::blocks_task_lists::PAGES,
        catalogue::blocks_team::PAGES,
        catalogue::blocks_team_sections::PAGES,
        catalogue::blocks_testimonials::PAGES,
        catalogue::blocks_trading::PAGES,
        catalogue::blocks_workflows::PAGES,
        catalogue::breadcrumb::PAGES,
    ]);
}
