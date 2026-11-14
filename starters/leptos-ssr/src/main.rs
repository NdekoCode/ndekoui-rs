//! The server: Axum renders the app, and serves the files cargo-leptos builds.

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::Router;
    use leptos::config::get_configuration;
    use leptos_axum::{LeptosRoutes, file_and_error_handler, generate_route_list};
    use leptos_ssr::app::{App, shell};

    let configuration =
        get_configuration(None).expect("cargo-leptos should set the Leptos options");
    let options = configuration.leptos_options;
    let address = options.site_addr;
    let routes = generate_route_list(App);

    let shell_options = options.clone();
    let render = move || shell(shell_options.clone());
    let router = Router::new();
    let router = router.leptos_routes(&options, routes, render);
    let router = router.fallback(file_and_error_handler(shell));
    let app = router.with_state(options);

    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .expect("the server address should be free");
    println!("Listening on http://{address}");
    axum::serve(listener, app.into_make_service())
        .await
        .expect("the server should keep running");
}

/// Without the `ssr` feature there is no server: cargo-leptos builds the
/// browser side from `lib.rs`.
#[cfg(not(feature = "ssr"))]
fn main() {}
