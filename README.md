# Medverse Rust SDK

A Rust client for the Medverse API. It is a blocking client built on `ureq`.

## API Documentation

For the underlying REST API, endpoints and authentication, see the official documentation:

- API guide: https://docs.medverse.com/developers/api/
- Outbound webhooks: https://docs.medverse.com/developers/outbound-webhooks/

## Features

- Posts: Create posts, comments and nested responses, with tags, polls, AMAs, links and media. Vote and delete.
- Blog Articles: List and read published articles.
- Group Messages: Send a message to a group you belong to.
- Outbound Webhooks: Create, update and delete endpoints, read deliveries and rotate the secret.
- Account: Your username, your communities, and revoking the token.
- Error Handling: Non-success responses return an error with the HTTP status and the raw response body.

## Medical Information

This SDK is for posts, articles, group messages and webhooks on Medverse. It does not give medical advice and does not read or store medical records.

- Do not send names, contact details, images or health information that could identify a patient.
- Do not use it for diagnosis, treatment, prescriptions or emergencies.
- What you publish must follow the laws and professional rules that apply to you.

## API Token

Create a token in your account settings, as shown in https://docs.medverse.com/developers/create-api-token/. The API needs an active paid membership. Keep the token on your server, never in a browser or an app.

## Installation

```bash
cargo add medverse
```

## Quick Start

### Initialize the Client

```rust
use medverse::*;

let token = std::env::var("MEDVERSE_API_TOKEN").unwrap();
let client = create_client(&token, "");
```

### Create a Post

```rust
let post = client.micropost.create(&CreateMicropostRequest {
    title: Some("New findings".into()),
    body: "Our study is published.".into(),
    tags: vec!["research".into()],
    ..Default::default()
})?;
println!("{} {}", post.public_id, post.link);
```

### Comment, Vote and Delete

```rust
client.micropost.create(&CreateMicropostRequest {
    body: "Thank you all.".into(),
    parent_micropost_public_id: Some(post.public_id.clone()),
    ..Default::default()
})?;
client.micropost.vote(&post.public_id)?;
client.micropost.delete(&post.public_id)?;
```

### Read the Blog

```rust
let published = client.blog.list(&ListBlogRequest { limit: Some(10), ..Default::default() })?;
let article = client.blog.get(&published.list[0].slug)?;
```

### Receive Webhooks

```rust
let endpoint = client.webhook.create(&CreateWebhookRequest {
    name: "My server".into(),
    url: "https://example.com/webhooks".into(),
    event_types: vec!["COMMENT_CREATED".into()],
    ..Default::default()
})?;
println!("{:?}", endpoint.secret);
```

Store the secret when it is created. Later reads leave it out.

## Error Handling

```rust
match client.account.me() {
    Ok(me) => println!("{}", me.username),
    Err(Error::Api(e)) => eprintln!("{} {} {}", e.status, e.message, e.body),
    Err(Error::Transport(message)) => eprintln!("{message}"),
}
```

`401` means the token is not valid, `402` means there is no active paid membership, `422` means a field is not accepted, and `429` means too many requests.

## Rate Limits

Each token may send 60 requests per minute.

## Tests

```bash
cargo test
```

The tests use a local mock and send nothing to Medverse. Set `MEDVERSE_TEST_TOKEN` to also run one live test, which only reads your username.

## License

MIT
