use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::prompt::PAGES,
        catalogue::query_builder::PAGES,
        catalogue::questionnaire::PAGES,
        catalogue::radio::PAGES,
        catalogue::rating::PAGES,
        catalogue::resizable::PAGES,
        catalogue::review::PAGES,
    ]);
}
