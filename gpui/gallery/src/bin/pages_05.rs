use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::avatar::PAGES,
        catalogue::avatar_generator::PAGES,
        catalogue::background::PAGES,
        catalogue::badge::PAGES,
        catalogue::banner::PAGES,
    ]);
}
