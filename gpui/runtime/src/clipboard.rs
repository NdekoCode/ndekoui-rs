use gpui::ClipboardItem;

use crate::state::runtime;

/// The system never refuses a text here, so the answer is always yes. It stays an answer because
/// the web editions can be refused.
pub async fn write_text(text: String) -> bool {
    let item = ClipboardItem::new_string(text);
    runtime::app().update(|cx| cx.write_to_clipboard(item));
    true
}
