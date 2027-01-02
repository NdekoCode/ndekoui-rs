use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::blocks_chat::PAGES,
        catalogue::blocks_contact::PAGES,
        catalogue::blocks_crypto::PAGES,
        catalogue::blocks_ctas::PAGES,
        catalogue::blocks_dashboards::PAGES,
        catalogue::blocks_docs::PAGES,
        catalogue::blocks_empty_states::PAGES,
        catalogue::blocks_error_pages::PAGES,
        catalogue::blocks_faqs::PAGES,
        catalogue::blocks_features::PAGES,
        catalogue::blocks_filters::PAGES,
        catalogue::blocks_footers::PAGES,
        catalogue::blocks_headers::PAGES,
        catalogue::blocks_help_center::PAGES,
        catalogue::blocks_heroes::PAGES,
        catalogue::blocks_integrations::PAGES,
        catalogue::blocks_legal::PAGES,
        catalogue::blocks_logo_clouds::PAGES,
        catalogue::blocks_maps::PAGES,
        catalogue::blocks_notifications::PAGES,
        catalogue::blocks_onboarding::PAGES,
    ]);
}
