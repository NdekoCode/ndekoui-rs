#![allow(dead_code, reason = "a page uses only some of the parts")]

use dioxus::prelude::*;

const DOWNLOAD_SCRIPT: &str = r#"
const [fileName, text] = await dioxus.recv();
const file = new Blob([text], { type: "text/plain;charset=utf-8" });
const url = URL.createObjectURL(file);
const link = document.createElement("a");
link.href = url;
link.download = fileName;
link.click();
window.setTimeout(() => URL.revokeObjectURL(url), 0);
"#;

const PRINT_SCRIPT: &str = r#"
const text = await dioxus.recv();
const frame = document.createElement("iframe");
frame.setAttribute("aria-hidden", "true");
frame.style.cssText = "position:fixed;width:0;height:0;border:0";
document.body.append(frame);
const page = frame.contentDocument;
const sheet = page.createElement("pre");
sheet.textContent = text;
page.body.append(sheet);
frame.contentWindow.addEventListener("afterprint", () => frame.remove());
frame.contentWindow.focus();
frame.contentWindow.print();
"#;

pub fn download_sheet(file_name: &str, text: &str) {
    let file = (file_name.to_string(), text.to_string());
    let script = document::eval(DOWNLOAD_SCRIPT);
    let _ = script.send(file);
}

pub fn print_sheet(text: &str) {
    let script = document::eval(PRINT_SCRIPT);
    let _ = script.send(text.to_string());
}
