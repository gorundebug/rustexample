use async_trait::async_trait;
use axum::extract::*;
use axum_extra::extract::CookieJar;
use bytes::Bytes;
use headers::Host;
use http::Method;
use serde::{Deserialize, Serialize};

use crate::{models, types::*};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum ProcessorderResponse {
    /// OK
    Status200_OK
    (models::ProcessOrderResponse)
}




/// Default
#[async_trait]
#[allow(clippy::ptr_arg)]
pub trait Default<E: std::fmt::Debug + Send + Sync + 'static = ()>: super::ErrorHandler<E> {
    /// Process Order.
    ///
    /// Processorder - POST /v1/processorder
    async fn processorder(
    &self,
    
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
            body: &models::ProcessOrderRequest,
    ) -> Result<ProcessorderResponse, E>;
}
