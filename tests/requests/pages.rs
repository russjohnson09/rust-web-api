use loco_rs::testing::prelude::*;
use rust_web_api::app::App;
use serial_test::serial;

#[tokio::test]
#[serial]
async fn can_get_splash_page() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/").await;
        assert_eq!(res.status_code(), 200);

        let body = res.text();
        assert!(body.contains("<!doctype html>"));
        assert!(body.contains("<h1>rust-web-api</h1>"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn unknown_page_returns_404() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/no-such-page").await;
        assert_eq!(res.status_code(), 404);
    })
    .await;
}
