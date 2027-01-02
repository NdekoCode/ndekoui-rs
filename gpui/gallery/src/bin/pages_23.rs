use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::textarea::PAGES,
        catalogue::time_picker::PAGES,
        catalogue::timeline::PAGES,
        catalogue::tooltip::PAGES,
        catalogue::tour::PAGES,
        catalogue::trace::PAGES,
    ]);
}
