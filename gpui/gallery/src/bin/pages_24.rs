use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::tooltip::PAGES,
        catalogue::tour::PAGES,
        catalogue::trace::PAGES,
        catalogue::trading::PAGES,
        catalogue::tree::PAGES,
    ]);
}
