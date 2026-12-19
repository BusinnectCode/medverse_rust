mod common;

use common::*;
use medverse::*;

fn path() -> String {
    format!("/api/v1/client/outbound-webhooks/{ID}")
}

#[test]
fn list_create_get_update_and_delete() {
    let (base, rx) = mock(200, format!("[{HOOK}]"));
    let hooks = create_client("t", &base).webhook.list().unwrap();
    assert_eq!(hooks[0].event_types, ["COMMENT_CREATED"]);
    assert!(hooks[0].secret.is_none());
    assert!(rx
        .recv()
        .unwrap()
        .starts_with("GET /api/v1/client/outbound-webhooks "));

    let (base, rx) = mock(201, HOOK.replace("\"name\"", "\"secret\":\"s\",\"name\""));
    let request = CreateWebhookRequest {
        name: "n".into(),
        url: "https://x.test".into(),
        event_types: vec!["COMMENT_CREATED".into()],
        is_active: None,
    };
    let made = create_client("t", &base).webhook.create(&request).unwrap();
    assert_eq!(made.secret.as_deref(), Some("s"));
    assert!(rx
        .recv()
        .unwrap()
        .ends_with(r#"{"name":"n","url":"https://x.test","event_types":["COMMENT_CREATED"]}"#));

    let (base, rx) = mock(200, HOOK.into());
    assert_eq!(create_client("t", &base).webhook.get(ID).unwrap().id, ID);
    assert!(rx.recv().unwrap().starts_with(&format!("GET {} ", path())));

    let (base, rx) = mock(200, HOOK.into());
    let changes = UpdateWebhookRequest {
        is_active: Some(false),
        ..Default::default()
    };
    create_client("t", &base)
        .webhook
        .update(ID, &changes)
        .unwrap();
    let seen = rx.recv().unwrap();
    assert!(seen.starts_with(&format!("PATCH {} ", path())));
    assert!(seen.ends_with(r#"{"is_active":false}"#));

    let (base, rx) = mock(204, String::new());
    create_client("t", &base).webhook.delete(ID).unwrap();
    assert!(rx
        .recv()
        .unwrap()
        .starts_with(&format!("DELETE {} ", path())));
}

#[test]
fn deliveries_and_rotate_secret() {
    let row = r#"{"list":[{"id":"d","endpoint_id":"1","event_id":"e","event_type":"COMMENT_CREATED","payload":{"event_id":"e"},"attempt_count":1,"dispatched_at":"2026-12-01T00:00:00Z"}]}"#;
    let (base, rx) = mock(200, row.into());
    let d = create_client("t", &base)
        .webhook
        .deliveries(ID, Some(10), None)
        .unwrap();
    assert_eq!(
        (d[0].attempt_count, d[0].payload["event_id"].as_str()),
        (1, Some("e"))
    );
    assert!(rx
        .recv()
        .unwrap()
        .starts_with(&format!("GET {}/deliveries?limit=10 ", path())));

    let (base, rx) = mock(200, HOOK.replace("\"name\"", "\"secret\":\"new\",\"name\""));
    let made = create_client("t", &base).webhook.rotate_secret(ID).unwrap();
    assert_eq!(made.secret.as_deref(), Some("new"));
    assert!(rx
        .recv()
        .unwrap()
        .starts_with(&format!("POST {}/rotate-secret ", path())));
}
