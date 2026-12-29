use loco_rs::testing::prelude::*;
use rust_web_api::app::App;
use serial_test::serial;

#[tokio::test]
#[serial]
async fn can_submit_and_list_scores() {
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .post("/api/scores")
            .json(&serde_json::json!({"player": "smoke", "score": 9000}))
            .await;
        assert_eq!(response.status_code(), 201);

        let response = request.get("/api/scores").await;
        assert_eq!(response.status_code(), 200);
        assert!(response.text().contains("\"smoke\""));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn rejects_empty_player() {
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .post("/api/scores")
            .json(&serde_json::json!({"player": "", "score": 1}))
            .await;
        assert_eq!(response.status_code(), 400);
    })
    .await;
}
