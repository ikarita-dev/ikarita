//! The API version 1 (14b): `POST /api/v1/shares`, and `GET` and `DELETE`
//! of `/api/v1/shares/<id>`.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ikarita_share::api::{self, PAGE_PREFIX};
use ikarita_share::{MAX_LOCKED, MIN_LOCKED, has_magic};
use serde::Serialize;

use crate::answer::{self, Answer};
use crate::platform::{Incoming, Limit, Meta, Platform, log_failure};
use crate::sender::{sender, token_matches};
use crate::share::{Share, key};
use crate::time::{DAY, rfc3339};

const POST_ROUTE: &str = "POST /api/v1/shares";
const GET_ROUTE: &str = "GET /api/v1/shares/<id>";
const DELETE_ROUTE: &str = "DELETE /api/v1/shares/<id>";

/// The answer `201` of a new share, in the order of 14b.
#[derive(Serialize)]
struct Created<'a> {
    id: &'a str,
    url: String,
    created: &'a str,
    expires: &'a str,
    bytes: usize,
}

/// The key of the sender for a binding.
fn sender_key(prefix: &str, request: &impl Incoming) -> String {
    format!(
        "{prefix}:{}",
        sender(request.header("CF-Connecting-IP").as_deref())
    )
}

/// True when the binding allows the request; a failure of the binding is
/// a failure of the service.
async fn allowed(
    platform: &impl Platform,
    limit: Limit,
    key: &str,
    route: &str,
) -> Result<bool, Answer> {
    platform.limit(limit, key).await.map_err(|error| {
        log_failure(platform, route, &error, None);
        answer::server_error()
    })
}

/// `POST /api/v1/shares`: the checks in their order, then the store.
pub async fn post(platform: &impl Platform, request: &mut impl Incoming, now: i64) -> Answer {
    match post_checked(platform, request, now).await {
        Ok(answer) | Err(answer) => answer,
    }
}

async fn post_checked(
    platform: &impl Platform,
    request: &mut impl Incoming,
    now: i64,
) -> Result<Answer, Answer> {
    // 1. The limits of the sender and of all new shares.
    let post_key = sender_key("post", request);
    if !allowed(platform, Limit::Post, &post_key, POST_ROUTE).await?
        || !allowed(platform, Limit::AllPosts, "all", POST_ROUTE).await?
    {
        return Err(answer::too_many());
    }
    // 2. The version.
    let version = request.header(&api::header("Version")).unwrap_or_default();
    if !api::is_version(&version) {
        return Err(answer::error(
            400,
            "bad-version",
            "The header of the version is 1 to 64 characters of 0-9, a-z, A-Z, ., - and +, and does not start with a dot.",
        ));
    }
    // 3. The view of that version.
    let view = platform
        .asset(&format!("/v/{version}/view.html"))
        .await
        .map_err(|error| {
            log_failure(platform, POST_ROUTE, &error, None);
            answer::server_error()
        })?;
    if view.is_none() {
        return Err(answer::error(
            422,
            "version-unknown",
            &format!("This service has no view for {} {version}.", api::NAME),
        ));
    }
    // 4. The days.
    let days = request
        .header(&api::header("Days"))
        .and_then(|text| api::days(&text))
        .ok_or_else(|| {
            answer::error(
                400,
                "bad-days",
                "The number of days is a whole number from 1 to 90.",
            )
        })?;
    // 5. The hash of the delete token.
    let hash = request
        .header(&api::header("Delete-Hash"))
        .unwrap_or_default();
    if !api::is_delete_hash(&hash) {
        return Err(answer::error(
            400,
            "bad-delete-hash",
            "The hash of the delete token is 64 lowercase hexadecimal characters.",
        ));
    }
    // 6. The length.
    let length = request
        .header("Content-Length")
        .filter(|text| !text.is_empty() && text.bytes().all(|c| c.is_ascii_digit()))
        .and_then(|text| text.parse::<u64>().ok())
        .ok_or_else(|| {
            answer::error(411, "length-required", "The request has no Content-Length.")
        })?;
    if length > MAX_LOCKED as u64 {
        return Err(answer::error(
            413,
            "too-large",
            &format!("The locked map is larger than {MAX_LOCKED} bytes (2 MiB)."),
        ));
    }
    // 7. The body: exactly `length` bytes of locked data.
    let not_locked = || {
        answer::error(
            400,
            "not-locked-data",
            "The body is not locked data: it must have exactly Content-Length bytes, at least 32, and start with IKS1.",
        )
    };
    let body = request.body().await.map_err(|_| not_locked())?;
    if body.len() as u64 != length || body.len() < MIN_LOCKED || !has_magic(&body) {
        return Err(not_locked());
    }
    // The store.
    let created = rfc3339(now);
    let expires = rfc3339(now + i64::from(days) * DAY);
    let random = platform.random().map_err(|error| {
        log_failure(platform, POST_ROUTE, &error, None);
        answer::server_error()
    })?;
    let id = URL_SAFE_NO_PAD.encode(random);
    let meta: Meta = [
        ("layout", "1"),
        ("version", version.as_str()),
        ("created", created.as_str()),
        ("expires", expires.as_str()),
        ("deleteHash", hash.as_str()),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value.to_owned()))
    .collect();
    let bytes = body.len();
    platform
        .put(&key(&id), body, &meta)
        .await
        .map_err(|error| {
            log_failure(platform, POST_ROUTE, &error, Some(&id));
            answer::server_error()
        })?;
    let url = format!("{}{PAGE_PREFIX}{id}", request.origin());
    Ok(Answer::json(
        201,
        &Created {
            id: &id,
            url,
            created: &created,
            expires: &expires,
            bytes,
        },
    ))
}

/// `GET /api/v1/shares/<id>`: the locked bytes.
pub async fn get(platform: &impl Platform, request: &impl Incoming, id: &str, now: i64) -> Answer {
    if !api::is_id(id) {
        return answer::bad_id();
    }
    match allowed(
        platform,
        Limit::Read,
        &sender_key("read", request),
        GET_ROUTE,
    )
    .await
    {
        Ok(true) => {}
        Ok(false) => return answer::too_many(),
        Err(answer) => return answer,
    }
    let (meta, bytes) = match platform.get(&key(id)).await {
        Ok(Some(found)) => found,
        Ok(None) => return answer::not_found(),
        Err(error) => {
            log_failure(platform, GET_ROUTE, &error, Some(id));
            return answer::server_error();
        }
    };
    let Some(share) = Share::read(&meta) else {
        log_failure(
            platform,
            GET_ROUTE,
            "the metadata of a share is not valid",
            None,
        );
        return answer::server_error();
    };
    if share.expired(now) {
        return stop(platform, id, &share, GET_ROUTE).await;
    }
    Answer::octets(bytes)
        .with(&api::header("Created"), &share.created)
        .with(&api::header("Expires"), &share.expires)
        .with(&api::header("Version"), &share.version)
}

/// Deletes an expired share and answers `410`.
async fn stop(platform: &impl Platform, id: &str, share: &Share, route: &str) -> Answer {
    if let Err(error) = platform.delete(&key(id)).await {
        log_failure(platform, route, &error, Some(id));
    }
    answer::stopped(&share.expires)
}

/// `DELETE /api/v1/shares/<id>`.
pub async fn delete(
    platform: &impl Platform,
    request: &impl Incoming,
    id: &str,
    now: i64,
) -> Answer {
    if !api::is_id(id) {
        return answer::bad_id();
    }
    match allowed(
        platform,
        Limit::Post,
        &sender_key("post", request),
        DELETE_ROUTE,
    )
    .await
    {
        Ok(true) => {}
        Ok(false) => return answer::too_many(),
        Err(answer) => return answer,
    }
    let token = request
        .header(&api::header("Delete-Token"))
        .unwrap_or_default();
    if !api::is_delete_token(&token) {
        return answer::error(
            400,
            "bad-delete-token",
            "The delete token is 43 characters of A-Z, a-z, 0-9, - and _.",
        );
    }
    let meta = match platform.head(&key(id)).await {
        Ok(Some(meta)) => meta,
        Ok(None) => return answer::not_found(),
        Err(error) => {
            log_failure(platform, DELETE_ROUTE, &error, Some(id));
            return answer::server_error();
        }
    };
    let Some(share) = Share::read(&meta) else {
        log_failure(
            platform,
            DELETE_ROUTE,
            "the metadata of a share is not valid",
            None,
        );
        return answer::server_error();
    };
    if !token_matches(&token, &share.delete_hash) {
        return answer::error(
            403,
            "wrong-delete-token",
            "The delete token is not the token of this share.",
        );
    }
    if let Err(error) = platform.delete(&key(id)).await {
        log_failure(platform, DELETE_ROUTE, &error, Some(id));
        return answer::server_error();
    }
    if share.expired(now) {
        return answer::stopped(&share.expires);
    }
    Answer::empty(204)
}
