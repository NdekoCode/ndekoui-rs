//! The app: a native window that shows the page Trunk builds.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let context = tauri::generate_context!();
    let builder = tauri::Builder::default();
    builder.run(context).expect("the Tauri app should start");
}
