//! The S3 store against a real server: `make media`, then
//! `S3_ENDPOINT_URL=… cargo test -p sk_media --features s3 -- --ignored`.

#![cfg(feature = "s3")]

use sk_media::ObjectStore;
use sk_media::s3::{S3Settings, S3Store};

fn store() -> S3Store {
    let settings = S3Settings::from_env()
        .expect("the S3 variables are complete")
        .expect("S3_ENDPOINT_URL names the test server");
    S3Store::new(settings).expect("valid settings")
}

#[tokio::test]
#[ignore = "needs an S3 server (make media) and the S3 variables"]
async fn an_object_kept_reads_back() {
    let store = store();
    store.ensure_bucket().await.expect("the bucket exists");
    // Twice: an existing bucket is fine.
    store
        .ensure_bucket()
        .await
        .expect("the bucket still exists");

    let key = format!("tests/{}.txt", uuid::Uuid::new_v4());
    store
        .put(&key, b"kept".to_vec(), "text/plain")
        .await
        .expect("the object is kept");
    assert_eq!(
        store.get(&key).await.expect("the store answers"),
        Some(b"kept".to_vec())
    );
    assert_eq!(
        store
            .get("tests/never-written.txt")
            .await
            .expect("the store answers"),
        None
    );
}
