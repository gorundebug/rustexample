# Task: `ProcessOrderSource`

> Rules: [`spec/rules.md`](../../rules.md)

Paths and commands below are relative to the generated project root.

| Field | Value |
|-------|-------|
| Language | `Rust` |
| Kind | `http-source` |
| File | `orderservice/src/internal/functions/endpoint/process_order_source.rs` |
| Service | `Order Service` |


## Behaviour

Accept orders with at least one item, unique nonempty item IDs and positive quantities; reject malformed or invalid requests as client errors.
Redact internal failure details in public item responses.
Reuse X-Request-ID when supplied, otherwise generate an order ID. Preserve customer, item, price, and X-Trace data, and apply the configured timeout of five seconds by default.
Return one response per order. When all items finish, use CONFIRMED only if every item was reserved; otherwise use PARTIALLY_CONFIRMED. If the deadline wins, return TIMED_OUT with the item results received so far.
Calculate the total from processed item prices, falling back to the submitted total when no item result arrived, and include individual item failures in the response.




## External contract

| Field | Value |
|-------|-------|
| Format | `openapi` |
| Source | `order_service_api/openapi/orderserviceapi/processorder/processorder.yaml` |
| Request | `ProcessOrderRequest` |
| Response | `ProcessOrderResponse` |



## Call example

Complete this command so that it can be copied and run from the project root while the project is running.
Replace `TODO_REQUEST` and every `{parameter}` with valid values, run the command and
replace `TODO_RESPONSE` with the response you received.

```bash
curl --fail-with-body -sS -X POST 'http://localhost:9091/v1/processorder' \
  -H 'Content-Type: application/json' \
  -d 'TODO_REQUEST'
```

Response:

```text
TODO_RESPONSE
```

## Stream types
- Emits into graph: `Order` — `orderservice/src/internal/types/order.rs`
- Receives graph result: `OrderState` — `orderservice/src/internal/types/order_state.rs`

## Checklist

- [x] Read `servicegen://authoring/endpoint-handlers` for the `http-source` task before implementation
- [x] Read [`spec/rules.md`](../../rules.md), especially the `Rust` section
- [x] Open `orderservice/src/internal/functions/endpoint/process_order_source.rs` and preserve its generated contract
- [x] Read `order_service_api/openapi/orderserviceapi/processorder/processorder.yaml`; change the source contract rather than generated bindings
- [x] Inspect emitted message type `Order` in `orderservice/src/internal/types/order.rs`
- [x] Inspect graph result type `OrderState` in `orderservice/src/internal/types/order_state.rs`
- [x] Implement the Rust function without changing its generated trait contract
- [x] Preserve `MessageContext` and await collector, sender and result operations
- [x] Add meaningful `#[cfg(test)]` coverage in the user-owned function module
- [x] Run `cargo test --workspace --all-targets`
- [x] Verify the endpoint/result lifecycle, including completion and error paths
- [ ] Start the project, run the command from `Call example` and record the response there
- [x] Re-read this checklist
- [x] Answer the current review units via `make architecture-check ARCHITECTURE_CHECK_ARGS="--review-queue --task orderservice/rust/endpoint/ProcessOrderSource/source"` and record answers through the checker (task ledger `review-endpoint.ProcessOrderSource.md`, model ledgers per subject)
- [x] Append to `spec/progress.md`: `- [x] orderservice/order/task-endpoint.ProcessOrderSource.md — ProcessOrderSource — Rust — done`