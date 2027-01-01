use ndekoui_gpui::page;

fn save_file(invoice: &Invoice) {
    let text = invoice_text_of(invoice);
    let file_name = format!("{}.txt", invoice.id);
    page::download(&file_name, &text);
}
