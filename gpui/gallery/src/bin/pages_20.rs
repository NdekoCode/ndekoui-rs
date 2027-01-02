use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::signature::PAGES,
        catalogue::slider::PAGES,
        catalogue::sortable::PAGES,
        catalogue::stepper::PAGES,
        catalogue::subtask::PAGES,
    ]);
}
