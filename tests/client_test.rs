mod common;

use common::*;
use medverse::*;

#[test]
fn api_error_carries_status_detail_and_body() {
    let (base, _rx) = mock(
        402,
        r#"{"detail":"An active paid membership is required"}"#.into(),
    );
    match create_client("t", &base).account.me() {
        Err(Error::Api(e)) => {
            assert_eq!(e.status, 402);
            assert_eq!(e.message, "An active paid membership is required");
            assert!(e.body.contains("detail"));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn account_calls() {
    let (base, rx) = mock(200, r#"{"username":"someone"}"#.into());
    let c = create_client("test-token", &base);
    assert_eq!(c.account.me().unwrap().username, "someone");
    let seen = rx.recv().unwrap();
    assert!(seen.starts_with("GET /api/v1/client/me HTTP/1.1"));
    assert!(seen
        .to_lowercase()
        .contains("user-api-token: test-token\r\n"));

    let row =
        r#"{"id":null,"name":"founders","total_members":3,"created_at":"2026-12-01T00:00:00"}"#;
    let (base, rx) = mock(200, page(row));
    let o = PageOptions {
        limit: Some(5),
        ..Default::default()
    };
    let r = create_client("t", &base).account.communities(&o).unwrap();
    assert_eq!((r.list[0].total_members, r.total_list), (3, 1));
    assert!(rx
        .recv()
        .unwrap()
        .starts_with("GET /api/v1/client/community/list?limit=5 "));

    let (base, rx) = mock(204, String::new());
    create_client("t", &base).account.revoke_token().unwrap();
    assert!(rx
        .recv()
        .unwrap()
        .starts_with("DELETE /api/v1/client/api-token "));
}

#[test]
fn live_smoke_test_read_only() {
    let Ok(token) = std::env::var("MEDVERSE_TEST_TOKEN") else {
        eprintln!("skipped: MEDVERSE_TEST_TOKEN not set");
        return;
    };
    assert!(!create_client(&token, "")
        .account
        .me()
        .unwrap()
        .username
        .is_empty());
}
