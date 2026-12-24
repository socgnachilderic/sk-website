//! The store over S3: RustFS, in development as in production.

use std::sync::Arc;
use std::time::Duration;

use reqwest::{Client, StatusCode, Url};
use rusty_s3::{Bucket, Credentials, S3Action, UrlStyle};

use crate::{ObjectStore, StorageError};

/// How long a signed request stays valid: it is sent at once.
const SIGNED_FOR: Duration = Duration::from_secs(60);
/// How long the store may take to answer: an image is a few hundred KB.
const TIMEOUT: Duration = Duration::from_secs(20);

/// Where the bucket is and how to reach it.
#[derive(Clone)]
pub struct S3Settings {
    /// The server's address, as `http://localhost:59000`.
    pub endpoint: String,
    pub bucket: String,
    pub region: String,
    pub access_key: String,
    pub secret_key: String,
}

impl std::fmt::Debug for S3Settings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("S3Settings")
            .field("endpoint", &self.endpoint)
            .field("bucket", &self.bucket)
            .field("region", &self.region)
            .finish_non_exhaustive()
    }
}

impl S3Settings {
    /// The settings in `S3_ENDPOINT_URL`, `S3_BUCKET`, `AWS_ACCESS_KEY_ID`
    /// and `AWS_SECRET_ACCESS_KEY` (and `AWS_REGION`, `us-east-1` by
    /// default), or `None` when the endpoint is not set. An empty variable
    /// counts as not set.
    ///
    /// # Errors
    ///
    /// The name of a variable missing while the endpoint is set.
    pub fn from_env() -> Result<Option<Self>, String> {
        let given = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
        let required = |name: &str| given(name).ok_or_else(|| name.to_owned());

        let Some(endpoint) = given("S3_ENDPOINT_URL") else {
            return Ok(None);
        };

        Ok(Some(Self {
            endpoint,
            bucket: required("S3_BUCKET")?,
            region: given("AWS_REGION").unwrap_or_else(|| "us-east-1".to_owned()),
            access_key: required("AWS_ACCESS_KEY_ID")?,
            secret_key: required("AWS_SECRET_ACCESS_KEY")?,
        }))
    }
}

/// A bucket of an S3 server, reached by path (`endpoint/bucket/key`), as
/// RustFS expects.
#[derive(Debug, Clone)]
pub struct S3Store {
    bucket: Bucket,
    credentials: Credentials,
    client: Client,
}

impl S3Store {
    /// # Errors
    ///
    /// [`StorageError`] when the endpoint is no `http`/`https` address or
    /// the TLS settings are refused.
    pub fn new(settings: S3Settings) -> Result<Self, StorageError> {
        let refused = |error: &dyn std::fmt::Display| StorageError(error.to_string());
        let roots = rustls::RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        let tls = rustls::ClientConfig::builder_with_provider(Arc::new(
            rustls::crypto::aws_lc_rs::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .map_err(|error| refused(&error))?
        .with_root_certificates(roots)
        .with_no_client_auth();
        let client = Client::builder()
            .tls_backend_preconfigured(tls)
            .connect_timeout(Duration::from_secs(3))
            .timeout(TIMEOUT)
            .build()
            .map_err(|error| refused(&error))?;
        Ok(Self {
            bucket: bucket(&settings)?,
            credentials: Credentials::new(settings.access_key, settings.secret_key),
            client,
        })
    }

    /// Creates the bucket unless it exists, so a new server needs no step
    /// by hand.
    ///
    /// # Errors
    ///
    /// [`StorageError`] when the server cannot be reached or refuses.
    pub async fn ensure_bucket(&self) -> Result<(), StorageError> {
        let head = self
            .bucket
            .head_bucket(Some(&self.credentials))
            .sign(SIGNED_FOR);
        let status = self.send(self.client.head(head)).await?.status();

        if status.is_success() {
            return Ok(());
        }

        if status != StatusCode::NOT_FOUND {
            return Err(StorageError(format!("the bucket answered {status}")));
        }

        // Outside `us-east-1`, S3 wants the region in the body; RustFS
        // takes an empty one.
        let create = self
            .bucket
            .create_bucket(&self.credentials)
            .sign(SIGNED_FOR);
        let response = self.send(self.client.put(create)).await?;
        checked(response).await.map(|_| {
            tracing::info!(bucket = self.bucket.name(), "media bucket created");
        })
    }

    async fn send(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<reqwest::Response, StorageError> {
        request
            .send()
            .await
            .map_err(|error| StorageError(error.without_url().to_string()))
    }
}

impl ObjectStore for S3Store {
    async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), StorageError> {
        let url = self
            .bucket
            .put_object(Some(&self.credentials), key)
            .sign(SIGNED_FOR);
        let request = self
            .client
            .put(url)
            .header(reqwest::header::CONTENT_TYPE, content_type)
            .body(bytes);
        checked(self.send(request).await?).await.map(|_| ())
    }

    async fn get(&self, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        let url = self
            .bucket
            .get_object(Some(&self.credentials), key)
            .sign(SIGNED_FOR);
        let response = self.send(self.client.get(url)).await?;

        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }

        let response = checked(response).await?;
        let bytes = response
            .bytes()
            .await
            .map_err(|error| StorageError(error.without_url().to_string()))?;
        Ok(Some(bytes.to_vec()))
    }
}

fn bucket(settings: &S3Settings) -> Result<Bucket, StorageError> {
    let endpoint = Url::parse(&settings.endpoint)
        .map_err(|error| StorageError(format!("invalid endpoint: {error}")))?;
    Bucket::new(
        endpoint,
        UrlStyle::Path,
        settings.bucket.clone(),
        settings.region.clone(),
    )
    .map_err(|error| StorageError(format!("invalid bucket: {error}")))
}

/// The response, unless the server refused: then its status and the start
/// of what it said (S3 explains in XML).
async fn checked(response: reqwest::Response) -> Result<reqwest::Response, StorageError> {
    let status = response.status();

    if status.is_success() {
        return Ok(response);
    }

    let said = response.text().await.unwrap_or_default();
    let said: String = said.chars().take(300).collect();
    Err(StorageError(format!("the store answered {status}: {said}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(endpoint: &str) -> S3Settings {
        S3Settings {
            endpoint: endpoint.to_owned(),
            bucket: "media".to_owned(),
            region: "us-east-1".to_owned(),
            access_key: "key".to_owned(),
            secret_key: "secret".to_owned(),
        }
    }

    #[test]
    fn the_secrets_stay_out_of_the_logs() {
        let shown = format!("{:?}", settings("http://localhost:59000"));
        assert!(shown.contains("localhost:59000"));
        assert!(!shown.contains("secret") && !shown.contains("key\""));
    }

    #[test]
    fn objects_are_reached_by_path() {
        let bucket = bucket(&settings("http://localhost:59000")).expect("a valid endpoint");
        let url = bucket.object_url("images/a.jpg");
        assert_eq!(url.as_str(), "http://localhost:59000/media/images/a.jpg");
    }

    #[test]
    fn an_endpoint_must_be_a_web_address() {
        assert!(bucket(&settings("localhost:59000")).is_err());
        assert!(bucket(&settings("ftp://localhost")).is_err());
    }
}
