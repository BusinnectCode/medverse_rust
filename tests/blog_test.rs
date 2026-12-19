mod common;

use common::*;
use medverse::*;

#[test]
fn published_articles_are_listed_and_read_by_slug() {
    let (base, rx) = mock(200, page(BLOG));
    let o = ListBlogRequest {
        category: Some("GUIDE".into()),
        language: Some("EN".into()),
        limit: Some(5),
        ..Default::default()
    };
    let r = create_client("t", &base).blog.list(&o).unwrap();
    assert_eq!(r.list[0].vote_count, 2);
    assert!(rx
        .recv()
        .unwrap()
        .starts_with("GET /api/v1/client/admin/blog/list?category=GUIDE&language=EN&limit=5 "));

    let (base, rx) = mock(200, "null".into());
    assert!(create_client("t", &base)
        .blog
        .get("none")
        .unwrap()
        .is_none());
    assert!(rx
        .recv()
        .unwrap()
        .starts_with("GET /api/v1/client/admin/blog?slug=none "));
}
