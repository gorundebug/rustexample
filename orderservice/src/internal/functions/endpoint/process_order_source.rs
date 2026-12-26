use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use async_trait::async_trait;
use axum::http::{HeaderValue, StatusCode, header::CONTENT_TYPE};
use chrono::Utc;
use tokio::sync::Mutex;
use uuid::Uuid;

use servicelib::{
    MessageContext, Payload,
    datasource::http::{
        EndpointHandler, HandlerData, HandlerError, HandlerResult, ResultCallback, ResultContext,
    },
    runtime::{
        datasource::StreamContext,
        environment::{RuntimeResult, ServiceEnvironment},
    },
};

use crate::internal::types::{Order, OrderState};
use example_model::types::{OrderItem, OrderItemResult};
use order_service_api::models::{
    ProcessOrderRequest, ProcessOrderResponse, ProcessOrderResponseItem,
};

#[derive(Clone)]
pub struct ProcessOrderSource {
    timeout_ms: Arc<AtomicU64>,
}

pub struct ProcessOrderSourceState {
    order: Arc<Order>,
    expected_items: usize,
    results: Vec<OrderItemResult>,
    response_sent: bool,
}

impl ProcessOrderSource {
    pub fn set_timeout_ms(&self, timeout_ms: u64) {
        self.timeout_ms.store(timeout_ms, Ordering::Release);
    }

    fn bad_request(data: &HandlerData, message: &str) -> HandlerError {
        data.set_status(StatusCode::BAD_REQUEST);
        data.set_header(
            CONTENT_TYPE,
            HeaderValue::from_static("text/plain; charset=utf-8"),
        );
        data.set_response_body(format!("{message}\n").into_bytes());
        message.to_owned().into()
    }
}

#[async_trait]
impl
    EndpointHandler<
        ProcessOrderSourceState,
        ProcessOrderRequest,
        ProcessOrderResponse,
        Order,
        OrderState,
        String,
    > for ProcessOrderSource
{
    async fn begin_request(
        &self,
        context: MessageContext,
        _stream: StreamContext<Order, OrderState, String>,
        data: HandlerData,
    ) -> Result<(MessageContext, ProcessOrderSourceState), HandlerError> {
        let body: ProcessOrderRequest = serde_json::from_slice(&data.body)
            .map_err(|error| Self::bad_request(&data, &format!("invalid JSON body: {error}")))?;
        if body.items.is_empty() {
            return Err(Self::bad_request(&data, "items must not be empty"));
        }
        if body.items.iter().any(|item| item.quantity <= 0) {
            return Err(Self::bad_request(&data, "all quantities must be positive"));
        }

        let mut item_ids = std::collections::HashSet::with_capacity(body.items.len());
        if body
            .items
            .iter()
            .any(|item| item.item_id.is_empty() || !item_ids.insert(&item.item_id))
        {
            return Err(Self::bad_request(
                &data,
                "item IDs must be nonempty and unique",
            ));
        }

        let order_id = data
            .headers
            .get("x-request-id")
            .and_then(|value| value.to_str().ok())
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        let trace_id = data
            .headers
            .get("x-trace")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        let items: Vec<_> = body
            .items
            .iter()
            .map(|item| OrderItem {
                order_id: order_id.clone(),
                item_id: item.item_id.clone(),
                sku: item.sku.clone(),
                quantity: item.quantity,
                unit_price: item.unit_price.unwrap_or_default(),
            })
            .collect();
        let total_amount = items
            .iter()
            .map(|item| item.unit_price * f64::from(item.quantity))
            .sum();
        let order = Order {
            id: order_id,
            customer_id: body.customer_id.unwrap_or_default(),
            items,
            total_amount,
            created_at: Utc::now(),
            trace_id,
        };
        let expected_items = order.items.len();
        let timeout = Duration::from_millis(self.timeout_ms.load(Ordering::Acquire));
        Ok((
            context.with_timeout_limit(timeout),
            ProcessOrderSourceState {
                order: Arc::new(order),
                expected_items,
                results: Vec::with_capacity(expected_items),
                response_sent: false,
            },
        ))
    }

    async fn consume_message(
        &self,
        context: MessageContext,
        stream: StreamContext<Order, OrderState, String>,
        state: Arc<Mutex<ProcessOrderSourceState>>,
        _data: HandlerData,
        result_context: Arc<
            ResultContext<
                ProcessOrderSourceState,
                ProcessOrderRequest,
                ProcessOrderResponse,
                Order,
                OrderState,
                String,
            >,
        >,
    ) -> HandlerResult {
        let order_id = state.lock().await.order.id.clone();
        let done = Arc::clone(&result_context);
        result_context.set_result_callback(
            order_id,
            ResultCallback::new(
                move |_context,
                      _stream,
                      state: Arc<Mutex<ProcessOrderSourceState>>,
                      value: Payload<OrderState>,
                      data| {
                    let done = Arc::clone(&done);
                    Box::pin(async move {
                        let mut state = state.lock().await;
                        if state.response_sent {
                            return true;
                        }
                        if value.status != "TIMED_OUT" {
                            state.results.extend(value.confirmed_items.iter().cloned());
                            if state.results.len() < state.expected_items {
                                return false;
                            }
                        }
                        let status = if value.status == "TIMED_OUT" {
                            value.status.clone()
                        } else if state.results.iter().all(|item| item.reserved) {
                            "CONFIRMED".to_owned()
                        } else {
                            "PARTIALLY_CONFIRMED".to_owned()
                        };
                        let mut total_amount: f64 = state
                            .results
                            .iter()
                            .map(|item| item.unit_price * f64::from(item.requested_qty))
                            .sum();
                        if state.results.is_empty() {
                            total_amount = state.order.total_amount;
                        }
                        let response = ProcessOrderResponse {
                            order_id: Some(state.order.id.clone()),
                            status: Some(status),
                            total_amount: Some(total_amount),
                            processed_at: Some(Utc::now()),
                            confirmed_items: (!state.results.is_empty()).then(|| {
                                state
                                    .results
                                    .iter()
                                    .map(|item| ProcessOrderResponseItem {
                                        item_id: Some(item.item_id.clone()),
                                        sku: Some(item.sku.clone()),
                                        available_qty: Some(item.available_qty),
                                        reserved: Some(item.reserved),
                                        status: Some(item.status.clone()),
                                        error: (!item.error.is_empty()).then(|| {
                                            if item.status == "OUT_OF_STOCK" {
                                                "Insufficient stock".to_owned()
                                            } else {
                                                "Order item processing failed".to_owned()
                                            }
                                        }),
                                    })
                                    .collect()
                            }),
                        };
                        match serde_json::to_vec(&response) {
                            Ok(body) => {
                                data.set_status(StatusCode::OK);
                                data.set_header(
                                    CONTENT_TYPE,
                                    HeaderValue::from_static("application/json"),
                                );
                                data.set_response_body(body);
                                state.response_sent = true;
                                done.done();
                                true
                            }
                            Err(_) => false,
                        }
                    })
                },
            ),
        );
        let order = Arc::clone(&state.lock().await.order);
        stream
            .collect_payload(context, Payload::Shared(order))
            .await;
        Ok(())
    }

    async fn get_message_id(
        &self,
        _context: &MessageContext,
        _stream: &StreamContext<Order, OrderState, String>,
        _state: Arc<Mutex<ProcessOrderSourceState>>,
        value: &OrderState,
    ) -> String {
        value.order_id.clone()
    }

    async fn end_request(
        &self,
        _context: MessageContext,
        _stream: StreamContext<Order, OrderState, String>,
        result: &HandlerResult,
        _state: Arc<Mutex<ProcessOrderSourceState>>,
        data: HandlerData,
    ) {
        if result.is_err() {
            data.set_status(StatusCode::INTERNAL_SERVER_ERROR);
            data.set_header(CONTENT_TYPE, HeaderValue::from_static("application/json"));
            data.set_response_body(br#"{"error":"internal server error"}"#.to_vec());
        }
    }
}

#[derive(Default)]
pub struct ProcessOrderSourceDependencies {}

pub async fn make_process_order_source(
    _context: MessageContext,
    _config: servicelib::runtime::config::HttpEndpointConfig,
    _environment: std::sync::Arc<dyn ServiceEnvironment>,
    _dependencies: Option<ProcessOrderSourceDependencies>,
) -> RuntimeResult<ProcessOrderSource> {
    Ok(ProcessOrderSource {
        timeout_ms: Arc::new(AtomicU64::new(5_000)),
    })
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_the_configured_timeout_to_be_updated() {
        let function = ProcessOrderSource {
            timeout_ms: Arc::new(AtomicU64::new(250)),
        };
        function.set_timeout_ms(500);
        assert_eq!(function.timeout_ms.load(Ordering::Relaxed), 500);
    }

    #[tokio::test]
    async fn http_endpoint_completes_order_and_rejects_bad_requests() {
        use axum::{
            body::{Body, to_bytes},
            http::Request,
        };
        use servicelib::{
            Consumer,
            api::HTTPMethodType,
            datasource::http::make_endpoint_consumer,
            operators::InputStream,
            runtime::{
                config::{
                    CallSemantics, HttpEndpointConfig, InputStreamConfig, RuntimeConfig,
                    StreamConfig,
                },
                environment::RuntimeEnvironment,
                stream::Stream,
            },
        };
        use tower::ServiceExt;
        struct Pipeline {
            results: Stream<OrderState>,
        }
        impl Consumer<Order> for Pipeline {
            async fn consume(&self, context: MessageContext, order: Payload<Order>) {
                assert_eq!(order.id, "order-1");
                assert_eq!(order.trace_id, "trace-1");
                assert_eq!(order.total_amount, 25.0);
                if order.customer_id == "cancel" {
                    context.cancel();
                    return;
                }
                let timed_out = order.customer_id == "timeout";
                let results = if timed_out {
                    vec![]
                } else {
                    order
                        .items
                        .iter()
                        .map(|item| OrderItemResult {
                            order_id: item.order_id.clone(),
                            item_id: item.item_id.clone(),
                            sku: item.sku.clone(),
                            requested_qty: item.quantity,
                            available_qty: item.quantity,
                            reserved: order.customer_id != "failure",
                            status: if order.customer_id == "failure" {
                                "PROCESSING_ERROR"
                            } else {
                                "CONFIRMED"
                            }
                            .into(),
                            unit_price: item.unit_price,
                            error: if order.customer_id == "failure" {
                                "private upstream host and credentials".into()
                            } else {
                                String::new()
                            },
                        })
                        .collect()
                };
                self.results
                    .emit(
                        context,
                        Payload::new(OrderState {
                            order_id: order.id.clone(),
                            status: if timed_out { "TIMED_OUT" } else { "CONFIRMED" }.into(),
                            confirmed_items: results,
                            total_amount: order.total_amount,
                            processed_at: Utc::now(),
                        }),
                    )
                    .await;
            }
        }
        let env = RuntimeEnvironment::default();
        let config = InputStreamConfig {
            stream: StreamConfig::new(1, "order input"),
            endpoint_id: 7,
        };
        let endpoint_config = HttpEndpointConfig {
            properties: Default::default(),
            id: 7,
            name: "process order".into(),
            id_data_connector: 8,
            tracing_enabled: false,
            http_method_type: HTTPMethodType::POST,
            path: "/orders".into(),
        };
        env.publish_runtime_config(Arc::new(
            RuntimeConfig::from_parts(
                CallSemantics::FunctionCall,
                [],
                [config.clone().into()],
                [],
                [],
                [],
                [],
            )
            .unwrap(),
        ))
        .unwrap();
        let input = InputStream::new(&config, env.clone());
        let result = Stream::new(&StreamConfig::new(2, "result"), env);
        input.set_source(&result).unwrap();
        input
            .stream()
            .try_set_consumer(Arc::new(Pipeline { results: result }), 2)
            .unwrap();
        let endpoint = make_endpoint_consumer(
            input,
            endpoint_config.clone(),
            "orders",
            ProcessOrderSource {
                timeout_ms: Arc::new(AtomicU64::new(5000)),
            },
        )
        .unwrap();
        let router = endpoint.router(&endpoint_config);
        let request = |body: String| {
            Request::builder()
                .method("POST")
                .uri("/orders")
                .header("X-Request-ID", "order-1")
                .header("X-Trace", "trace-1")
                .body(Body::from(body))
                .unwrap()
        };
        for (customer, status) in [
            ("customer", "CONFIRMED"),
            ("timeout", "TIMED_OUT"),
            ("failure", "PARTIALLY_CONFIRMED"),
        ] {
            let body=serde_json::json!({"customer_id":customer,"items":[{"item_id":"item-1","sku":"SKU-001","quantity":2,"unit_price":12.5}]}).to_string();
            let response = router.clone().oneshot(request(body)).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let body = to_bytes(response.into_body(), 65536).await.unwrap();
            let response: ProcessOrderResponse = serde_json::from_slice(&body).unwrap();
            assert_eq!(response.order_id.as_deref(), Some("order-1"));
            assert_eq!(response.status.as_deref(), Some(status));
            assert_eq!(response.total_amount, Some(25.0));
            if customer == "failure" {
                assert_eq!(
                    response.confirmed_items.as_ref().unwrap()[0]
                        .error
                        .as_deref(),
                    Some("Order item processing failed")
                );
            }
        }
        for body in [
            "invalid",
            r#"{"items":[]}"#,
            r#"{"items":[{"item_id":"one","sku":"SKU-001","quantity":0}]}"#,
        ] {
            let response = router
                .clone()
                .oneshot(request(body.to_owned()))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        }
        let body=serde_json::json!({"customer_id":"cancel","items":[{"item_id":"item-1","sku":"SKU-001","quantity":2,"unit_price":12.5}]}).to_string();
        let response = router.oneshot(request(body)).await.unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }
}
