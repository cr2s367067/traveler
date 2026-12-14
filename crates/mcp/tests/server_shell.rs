mod common;

#[tokio::test]
async fn server_starts_with_name_traveler() {
    let h = common::start().await;
    let info = h.client.peer_info().unwrap();
    assert_eq!(info.server_info.as_ref().unwrap().name, "traveler");
    h.client.cancel().await.unwrap();
}
