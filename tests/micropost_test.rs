mod common;

use common::*;
use medverse::*;

const CREATED: &str = r#"{"public_id":"p1","link":"/post/p1"}"#;

#[test]
fn create_sends_a_form_and_leaves_out_what_is_not_set() {
    let (base, rx) = mock(201, CREATED.into());
    let r = CreateMicropostRequest {
        title: Some("Hello".into()),
        body: "First post".into(),
        tags: vec!["product".into(), "ai".into()],
        is_promotion: Some(true),
        ..Default::default()
    };
    let post = create_client("t", &base).micropost.create(&r).unwrap();
    assert_eq!(
        (post.public_id.as_str(), post.link.as_str()),
        ("p1", "/post/p1")
    );
    let seen = rx.recv().unwrap();
    assert!(seen.starts_with("POST /api/v1/client/micropost "));
    assert!(seen.contains("name=\"title\"\r\n\r\nHello\r\n"));
    assert!(seen.contains("name=\"post_type\"\r\n\r\nTEXT\r\n"));
    assert!(seen.contains("name=\"tags\"\r\n\r\n[\"product\",\"ai\"]\r\n"));
    assert!(seen.contains("name=\"is_promotion\"\r\n\r\ntrue\r\n"));
    assert!(!seen.contains("allow_comments"));
}

#[test]
fn create_sends_a_file_and_the_parent_ids() {
    let (base, rx) = mock(201, CREATED.into());
    let r = CreateMicropostRequest {
        body: "Nice".into(),
        post_type: PostType::Media,
        parent_micropost_public_id: Some("p1".into()),
        parent_micropost_comment_public_id: Some("c1".into()),
        file: Some(FilePayload {
            filename: "a.png".into(),
            bytes: b"abc".to_vec(),
            mime_type: Some("image/png".into()),
        }),
        ..Default::default()
    };
    create_client("t", &base).micropost.create(&r).unwrap();
    let seen = rx.recv().unwrap();
    assert!(seen.contains("name=\"parent_micropost_public_id\"\r\n\r\np1\r\n"));
    assert!(seen.contains("name=\"parent_micropost_comment_public_id\"\r\n\r\nc1\r\n"));
    assert!(seen
        .contains("name=\"file\"; filename=\"a.png\"\r\nContent-Type: image/png\r\n\r\nabc\r\n"));
}

#[test]
fn delete_and_vote_name_the_post_in_the_query() {
    let (base, rx) = mock(204, String::new());
    create_client("t", &base).micropost.delete("a b").unwrap();
    assert!(rx
        .recv()
        .unwrap()
        .starts_with("DELETE /api/v1/client/micropost?public_id=a%20b "));

    let (base, rx) = mock(200, r#"{"user_voted":true}"#.into());
    assert!(
        create_client("t", &base)
            .micropost
            .vote(ID)
            .unwrap()
            .user_voted
    );
    assert!(rx.recv().unwrap().starts_with(&format!(
        "PATCH /api/v1/client/micropost/vote?public_id={ID} "
    )));
}

#[test]
fn chat_sends_a_group_message() {
    let (base, rx) = mock(201, r#"{"public_id":"m1","link":"/chat/thread/7"}"#.into());
    let m = create_client("t", &base)
        .chat
        .send_message("7", "Hello")
        .unwrap();
    assert_eq!(m.link, "/chat/thread/7");
    let seen = rx.recv().unwrap();
    assert!(seen.starts_with("POST /api/v1/client/chat/thread/message "));
    assert!(seen.contains(r#""thread_public_id":"7""#) && seen.contains(r#""message":"Hello""#));
}
