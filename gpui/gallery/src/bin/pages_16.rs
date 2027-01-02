use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::notification::PAGES,
        catalogue::number_field::PAGES,
        catalogue::pagination::PAGES,
        catalogue::payment::PAGES,
        catalogue::phone_input::PAGES,
        catalogue::popover::PAGES,
    ]);
}
