// Written by `cargo xtask sync-templates` from starters/. Do not edit.

pub type Files = &'static [(&'static str, &'static [u8])];

#[rustfmt::skip]
pub const LEPTOS: Files = &[
    (".gitignore", include_bytes!("../templates/leptos-csr/.gitignore.stored")),
    ("Cargo.lock", include_bytes!("../templates/leptos-csr/Cargo.lock")),
    ("Cargo.toml", include_bytes!("../templates/leptos-csr/Cargo.toml.stored")),
    ("README.md", include_bytes!("../templates/leptos-csr/README.md")),
    ("Trunk.toml", include_bytes!("../templates/leptos-csr/Trunk.toml")),
    ("index.html", include_bytes!("../templates/leptos-csr/index.html")),
    ("src/main.rs", include_bytes!("../templates/leptos-csr/src/main.rs")),
    ("style/main.css", include_bytes!("../templates/leptos-csr/style/main.css")),
    ("style/ndeko.css", include_bytes!("../templates/leptos-csr/style/ndeko.css")),
];

#[rustfmt::skip]
pub const LEPTOS_SSR: Files = &[
    (".gitignore", include_bytes!("../templates/leptos-ssr/.gitignore.stored")),
    ("Cargo.lock", include_bytes!("../templates/leptos-ssr/Cargo.lock")),
    ("Cargo.toml", include_bytes!("../templates/leptos-ssr/Cargo.toml.stored")),
    ("README.md", include_bytes!("../templates/leptos-ssr/README.md")),
    ("src/app.rs", include_bytes!("../templates/leptos-ssr/src/app.rs")),
    ("src/lib.rs", include_bytes!("../templates/leptos-ssr/src/lib.rs")),
    ("src/main.rs", include_bytes!("../templates/leptos-ssr/src/main.rs")),
    ("style/main.css", include_bytes!("../templates/leptos-ssr/style/main.css")),
    ("style/ndeko.css", include_bytes!("../templates/leptos-ssr/style/ndeko.css")),
];

#[rustfmt::skip]
pub const LEPTOS_TAURI: Files = &[
    (".gitignore", include_bytes!("../templates/leptos-tauri/.gitignore.stored")),
    ("Cargo.lock", include_bytes!("../templates/leptos-tauri/Cargo.lock")),
    ("Cargo.toml", include_bytes!("../templates/leptos-tauri/Cargo.toml.stored")),
    ("README.md", include_bytes!("../templates/leptos-tauri/README.md")),
    ("Trunk.toml", include_bytes!("../templates/leptos-tauri/Trunk.toml")),
    ("index.html", include_bytes!("../templates/leptos-tauri/index.html")),
    ("src-tauri/.gitignore", include_bytes!("../templates/leptos-tauri/src-tauri/.gitignore.stored")),
    ("src-tauri/Cargo.toml", include_bytes!("../templates/leptos-tauri/src-tauri/Cargo.toml.stored")),
    ("src-tauri/build.rs", include_bytes!("../templates/leptos-tauri/src-tauri/build.rs")),
    ("src-tauri/capabilities/default.json", include_bytes!("../templates/leptos-tauri/src-tauri/capabilities/default.json")),
    ("src-tauri/icons/128x128.png", include_bytes!("../templates/leptos-tauri/src-tauri/icons/128x128.png")),
    ("src-tauri/icons/128x128@2x.png", include_bytes!("../templates/leptos-tauri/src-tauri/icons/128x128@2x.png")),
    ("src-tauri/icons/32x32.png", include_bytes!("../templates/leptos-tauri/src-tauri/icons/32x32.png")),
    ("src-tauri/icons/Square107x107Logo.png", include_bytes!("../templates/leptos-tauri/src-tauri/icons/Square107x107Logo.png")),
    ("src-tauri/icons/Square142x142Logo.png", include_bytes!("../templates/leptos-tauri/src-tauri/icons/Square142x142Logo.png")),
    ("src-tauri/icons/Square150x150Logo.png", include_bytes!("../templates/leptos-tauri/src-tauri/icons/Square150x150Logo.png")),
    ("src-tauri/icons/Square284x284Logo.png", include_bytes!("../templates/leptos-tauri/src-tauri/icons/Square284x284Logo.png")),
    ("src-tauri/icons/Square30x30Logo.png", include_bytes!("../templates/leptos-tauri/src-tauri/icons/Square30x30Logo.png")),
    ("src-tauri/icons/Square310x310Logo.png", include_bytes!("../templates/leptos-tauri/src-tauri/icons/Square310x310Logo.png")),
    ("src-tauri/icons/Square44x44Logo.png", include_bytes!("../templates/leptos-tauri/src-tauri/icons/Square44x44Logo.png")),
    ("src-tauri/icons/Square71x71Logo.png", include_bytes!("../templates/leptos-tauri/src-tauri/icons/Square71x71Logo.png")),
    ("src-tauri/icons/Square89x89Logo.png", include_bytes!("../templates/leptos-tauri/src-tauri/icons/Square89x89Logo.png")),
    ("src-tauri/icons/StoreLogo.png", include_bytes!("../templates/leptos-tauri/src-tauri/icons/StoreLogo.png")),
    ("src-tauri/icons/icon.icns", include_bytes!("../templates/leptos-tauri/src-tauri/icons/icon.icns")),
    ("src-tauri/icons/icon.ico", include_bytes!("../templates/leptos-tauri/src-tauri/icons/icon.ico")),
    ("src-tauri/icons/icon.png", include_bytes!("../templates/leptos-tauri/src-tauri/icons/icon.png")),
    ("src-tauri/src/lib.rs", include_bytes!("../templates/leptos-tauri/src-tauri/src/lib.rs")),
    ("src-tauri/src/main.rs", include_bytes!("../templates/leptos-tauri/src-tauri/src/main.rs")),
    ("src-tauri/tauri.conf.json", include_bytes!("../templates/leptos-tauri/src-tauri/tauri.conf.json")),
    ("src/main.rs", include_bytes!("../templates/leptos-tauri/src/main.rs")),
    ("style/main.css", include_bytes!("../templates/leptos-tauri/style/main.css")),
    ("style/ndeko.css", include_bytes!("../templates/leptos-tauri/style/ndeko.css")),
];

#[rustfmt::skip]
pub const DIOXUS: Files = &[
    (".gitignore", include_bytes!("../templates/dioxus/.gitignore.stored")),
    ("Cargo.lock", include_bytes!("../templates/dioxus/Cargo.lock")),
    ("Cargo.toml", include_bytes!("../templates/dioxus/Cargo.toml.stored")),
    ("Dioxus.toml", include_bytes!("../templates/dioxus/Dioxus.toml")),
    ("README.md", include_bytes!("../templates/dioxus/README.md")),
    ("assets/tailwind.css", include_bytes!("../templates/dioxus/assets/tailwind.css")),
    ("ndeko.css", include_bytes!("../templates/dioxus/ndeko.css")),
    ("src/main.rs", include_bytes!("../templates/dioxus/src/main.rs")),
    ("tailwind.css", include_bytes!("../templates/dioxus/tailwind.css")),
];

#[rustfmt::skip]
pub const GPUI: Files = &[
    (".gitignore", include_bytes!("../templates/gpui/.gitignore.stored")),
    ("Cargo.toml", include_bytes!("../templates/gpui/Cargo.toml.stored")),
    ("README.md", include_bytes!("../templates/gpui/README.md")),
    ("src/main.rs", include_bytes!("../templates/gpui/src/main.rs")),
];
