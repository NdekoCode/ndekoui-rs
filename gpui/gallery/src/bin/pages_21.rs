use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::switch::PAGES,
        catalogue::table::PAGES,
        catalogue::tabs::PAGES,
        catalogue::tags_input::PAGES,
        catalogue::teams::PAGES,
    ]);
}
