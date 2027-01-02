use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::emoji_picker::PAGES,
        catalogue::event_calendar::PAGES,
        catalogue::file_upload::PAGES,
        catalogue::gantt::PAGES,
        catalogue::illustration::PAGES,
        catalogue::image_cropper::PAGES,
    ]);
}
