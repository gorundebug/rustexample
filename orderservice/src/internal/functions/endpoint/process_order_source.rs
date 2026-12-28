use std::{sync::Arc, time::Duration};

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

const ORDER_TIMEOUT: Duration = Duration::from_secs(5);

/// Accept orders with at least one item, unique nonempty item IDs and positive quantities; reject
/// malformed or invalid requests as client errors.
/// Redact internal failure details in public item responses.
/// Reuse X-Request-ID when supplied, otherwise generate an order ID. Preserve customer, item,
/// price, and X-Trace data, and limit processing to five seconds.
/// Return one response per order. When all items finish, use CONFIRMED only if every item was
/// reserved; otherwise use PARTIALLY_CONFIRMED. If the deadline wins, return TIMED_OUT with the
/// item results received so far.
/// Calculate the total from processed item prices, falling back to the submitted total when no
/// item result arrived, and include individual item failures in the response.
#[derive(Clone)]
pub struct ProcessOrderSource;

pub struct ProcessOrderSourceState {
    order: Arc<Order>,
    expected_items: usize,
    results: Vec<OrderItemResult>,
    response_sent: bool,
}

/// A request body that is not an order.
#[derive(Debug)]
struct InvalidBody(serde_json::Error);

impl std::fmt::Display for InvalidBody {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "invalid JSON body: {}", self.0)
    }
}

impl std::error::Error for InvalidBody {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

impl ProcessOrderSource {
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
        let body: ProcessOrderRequest = serde_json::from_slice(&data.body).map_err(|error| {
            let error = InvalidBody(error);
            Self::bad_request(&data, &error.to_string());
            HandlerError::from(error)
        })?;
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
        Ok((
            context.with_timeout_limit(ORDER_TIMEOUT),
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
                            Err(error) => {
                                tracing::error!(
                                    error = &error as &(dyn std::error::Error + 'static),
                                    "order response encoding failed"
                                );
                                false
                            }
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
        if let Err(error) = result {
            tracing::error!(
                error = error.as_ref() as &(dyn std::error::Error + 'static),
                "order request failed"
            );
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
    Ok(ProcessOrderSource)
}
#[cfg(test)]
mod tests {
    use super::*;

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
                let remaining = context.deadline().unwrap() - tokio::time::Instant::now();
                assert!(remaining > Duration::from_secs(4) && remaining <= Duration::from_secs(5));
                if order.customer_id == "generated" {
                    assert!(Uuid::parse_str(&order.id).is_ok());
                } else {
                    assert_eq!(order.id, "order-1");
                    assert_eq!(order.trace_id, "trace-1");
                    assert_eq!(order.total_amount, 25.0);
                }
                if order.customer_id == "cancel" {
                    context.cancel();
                    return;
                }
                assert_eq!(order.items[0].order_id, order.id);
                let timed_out = order.customer_id.starts_with("timeout");
                // An item without a result is still being processed at the timeout.
                let processed = match order.customer_id.as_str() {
                    "timeout" => 0,
                    "timeout after one item" => 1,
                    _ => order.items.len(),
                };
                let results: Vec<OrderItemResult> = order
                    .items
                    .iter()
                    .take(processed)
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
                    .collect();
                let state = |status: &str, confirmed_items| {
                    Payload::new(OrderState {
                        order_id: order.id.clone(),
                        status: status.into(),
                        confirmed_items,
                        total_amount: order.total_amount,
                        processed_at: Utc::now(),
                    })
                };
                for result in results {
                    self.results
                        .emit(context.clone(), state("CONFIRMED", vec![result]))
                        .await;
                }
                if timed_out {
                    self.results.emit(context, state("TIMED_OUT", vec![])).await;
                }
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
            make_process_order_source(
                MessageContext::default(),
                endpoint_config.clone(),
                Arc::new(RuntimeEnvironment::default()),
                None,
            )
            .await
            .unwrap(),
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
        for (customer, status, total, items) in [
            ("customer", "CONFIRMED", 25.0, 2),
            ("timeout", "TIMED_OUT", 25.0, 0),
            ("timeout after one item", "TIMED_OUT", 20.0, 1),
            ("failure", "PARTIALLY_CONFIRMED", 25.0, 2),
        ] {
            let body = serde_json::json!({"customer_id": customer, "items": [
                {"item_id": "item-1", "sku": "SKU-001", "quantity": 2, "unit_price": 10.0},
                {"item_id": "item-2", "sku": "SKU-002", "quantity": 1, "unit_price": 5.0},
            ]})
            .to_string();
            let response = router.clone().oneshot(request(body)).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let body = to_bytes(response.into_body(), 65536).await.unwrap();
            let response: ProcessOrderResponse = serde_json::from_slice(&body).unwrap();
            assert_eq!(response.order_id.as_deref(), Some("order-1"));
            assert_eq!(response.status.as_deref(), Some(status));
            assert_eq!(response.total_amount, Some(total));
            assert_eq!(response.confirmed_items.as_ref().map_or(0, Vec::len), items);
            if customer == "failure" {
                assert_eq!(
                    response.confirmed_items.as_ref().unwrap()[0]
                        .error
                        .as_deref(),
                    Some("Order item processing failed")
                );
            }
        }
        let without_id = Request::builder()
            .method("POST")
            .uri("/orders")
            .body(Body::from(
                r#"{"customer_id":"generated","items":[{"item_id":"one","sku":"SKU-001","quantity":1}]}"#,
            ))
            .unwrap();
        let response = router.clone().oneshot(without_id).await.unwrap();
        let body = to_bytes(response.into_body(), 65536).await.unwrap();
        let response: ProcessOrderResponse = serde_json::from_slice(&body).unwrap();
        assert!(Uuid::parse_str(&response.order_id.unwrap()).is_ok());
        for body in [
            "invalid",
            r#"{"items":[]}"#,
            r#"{"items":[{"item_id":"one","sku":"SKU-001","quantity":0}]}"#,
            r#"{"items":[{"item_id":"","sku":"SKU-001","quantity":1}]}"#,
            r#"{"items":[{"item_id":"one","sku":"SKU-001","quantity":1},{"item_id":"one","sku":"SKU-001","quantity":1}]}"#,
        ] {
            let response = router
                .clone()
                .oneshot(request(body.to_owned()))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        }
        let body=serde_json::json!({"customer_id":"cancel","items":[{"item_id":"item-1","sku":"SKU-001","quantity":2,"unit_price":12.5}]}).to_string();
        let errors = crate::internal::functions::test_support::RecordedErrors::default();
        let _subscriber = tracing::subscriber::set_default(errors.clone());
        let response = router.oneshot(request(body)).await.unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body = to_bytes(response.into_body(), 65536).await.unwrap();
        assert_eq!(&body[..], br#"{"error":"internal server error"}"#);
        assert!(!errors.take().is_empty());
    }
}
