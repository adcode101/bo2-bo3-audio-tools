use tauri::{Builder, Wry};
use tauri::http::{Response, Request};

fn main() {
    Builder::<Wry>::default()
        .register_uri_scheme_protocol("bo2", |_app, request| {
            Response::builder()
                .status(200)
                .body(vec![])
        });
}
