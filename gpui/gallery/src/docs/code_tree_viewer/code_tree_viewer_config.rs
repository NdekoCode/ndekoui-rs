use ndekoui_gpui::prelude::*;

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

pub struct CodeTreeViewerConfig {
    key: Key,
}

component!(CodeTreeViewerConfig);
ndekoui_gpui::default_new!(CodeTreeViewerConfig);

#[allow(dead_code)]
impl CodeTreeViewerConfig {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CodeTreeViewerConfig {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let files = FILES.map(file_of);

        CodeTreeViewer::new()
            .look(
                Look::new()
                    .w_full()
                    .max_w(rems(42.0))
                    .md(|look| look.h_72()),
            )
            .aria_label("Configuration files")
            .files(files.to_vec())
            .show_line_numbers(false)
    }
}
