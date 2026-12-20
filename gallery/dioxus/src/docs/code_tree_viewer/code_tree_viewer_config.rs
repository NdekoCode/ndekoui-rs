//! The configuration files of ndekoui's Code tree viewer page, as
//! `app/docs/code-tree-viewer/code-tree-viewer-config.tsx` draws it.

use dioxus::prelude::*;

use crate::components::core::code_tree_viewer::{CodeTreeFile, CodeTreeViewer};

const FILES: [(&str, &str); 3] = [
    (
        "config/tokens.css",
        r##":root {
  --radius: 0.625rem;
  --ease-out-strong: cubic-bezier(0.23, 1, 0.32, 1);
  --ease-drawer: cubic-bezier(0.32, 0.72, 0, 1);
}"##,
    ),
    (
        "config/site.json",
        r##"{
  "name": "Fernhill Studio",
  "locale": "en-GB",
  "contact": "hello@fernhill.example"
}"##,
    ),
    (
        "scripts/release.sh",
        r##"#!/usr/bin/env sh
set -e

pnpm build
pnpm test
echo "Ready to publish""##,
    ),
];

fn file_of((path, code): (&str, &str)) -> CodeTreeFile {
    CodeTreeFile {
        path: path.to_string(),
        code: code.to_string(),
        language: None,
    }
}

#[component]
pub fn CodeTreeViewerConfig() -> Element {
    let files = FILES.map(file_of);

    rsx! {
        CodeTreeViewer {
            aria_label: "Configuration files",
            files: files.to_vec(),
            show_line_numbers: false,
            class: "w-full max-w-2xl md:h-72",
        }
    }
}
