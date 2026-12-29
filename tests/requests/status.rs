use loco_rs::testing::prelude::*;
use rust_web_api::app::App;
use serial_test::serial;

#[tokio::test]
#[serial]
async fn can_get_health_and_status() {
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get("/health").await;
        assert_eq!(response.status_code(), 200);
        assert!(response.text().contains("\"ok\""));

        let response = request.get("/status").await;
        assert_eq!(response.status_code(), 200);
        assert!(response.text().contains("build_time"));
    })
    .await;
}
