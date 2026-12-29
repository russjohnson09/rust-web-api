#![allow(clippy::missing_errors_doc)]
#![allow(clippy::unused_async)]
use loco_rs::prelude::*;

use crate::views::pages;

#[debug_handler]
pub async fn home() -> Result<Response> {
    page("index")
}

#[debug_handler]
pub async fn show(Path(slug): Path<String>) -> Result<Response> {
    page(&slug)
}

/// `content/pages/<slug>.md` rendered as HTML, or a 404 for unknown slugs.
fn page(slug: &str) -> Result<Response> {
    match pages::render(slug) {
        Some(html) => format::html(&html),
        None => not_found(),
    }
}

pub fn routes() -> Routes {
    Routes::new().add("/", get(home)).add("/{slug}", get(show))
}
