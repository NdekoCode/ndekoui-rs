use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::answer::PAGES,
        catalogue::aside::PAGES,
        catalogue::assistant::PAGES,
        catalogue::audio_player::PAGES,
    ]);
}
