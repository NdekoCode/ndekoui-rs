use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::data_grid::PAGES,
        catalogue::dialog::PAGES,
        catalogue::diff_viewer::PAGES,
        catalogue::dock::PAGES,
        catalogue::drawer::PAGES,
        catalogue::dropdown::PAGES,
        catalogue::editor::PAGES,
        catalogue::effect::PAGES,
    ]);
}
