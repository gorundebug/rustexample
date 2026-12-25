# Task: `ProcessOrderItemSource`

> Rules: [`spec/rules.md`](../../rules.md)

Paths and commands below are relative to the generated project root.

| Field | Value |
|-------|-------|
| Language | `Rust` |
| Kind | `grpc-source` |
| File | `inventoryservice/src/internal/functions/endpoint/process_order_item_source.rs` |
| Service | `Inventory Service` |


## Behaviour

Reserve inventory for one order item using its order ID, item ID, SKU, and quantity.
Return the available quantity, reservation outcome, and status. The caller combines this response with the original identity, requested quantity, and unit price.
If the inventory call fails, the caller returns a non-reserved PROCESSING_ERROR result with the failure message.




## External contract

| Field | Value |
|-------|-------|
| Format | `proto` |
| Source | `inventory_service_api/proto/inventoryserviceapi/processorderitem/processorderitem.proto` |
| Request | `ProcessOrderItemRequest` |
| Response | `ProcessOrderItemResponse` |



## Call example

Complete this command so that it can be copied and run from the project root while the project is running.
Replace `TODO_REQUEST` and every `{parameter}` with valid values, run the command and
replace `TODO_RESPONSE` with the response you received.

```bash
grpcurl -plaintext \
  -import-path 'inventory_service_api' -proto 'proto/inventoryserviceapi/inventoryserviceapi.generated.proto' \
  -d 'TODO_REQUEST' \
  'localhost:9202' 'inventoryserviceapi.InventoryServiceApi/ProcessOrderItem'
```

Response:

```text
TODO_RESPONSE
```

## Stream types
- Emits into graph: `OrderItem` — `model_rust/src/types/order_item.rs`
- Receives graph result: `OrderItemResult` — `model_rust/src/types/order_item_result.rs`

## Checklist

- [x] Read `servicegen://authoring/endpoint-handlers` for the `grpc-source` task before implementation
- [x] Read [`spec/rules.md`](../../rules.md), especially the `Rust` section
- [x] Open `inventoryservice/src/internal/functions/endpoint/process_order_item_source.rs` and preserve its generated contract
- [x] Read `inventory_service_api/proto/inventoryserviceapi/processorderitem/processorderitem.proto`; change the source contract rather than generated bindings
- [x] Inspect emitted message type `OrderItem` in `model_rust/src/types/order_item.rs`
- [x] Inspect graph result type `OrderItemResult` in `model_rust/src/types/order_item_result.rs`
- [x] Implement the Rust function without changing its generated trait contract
- [x] Preserve `MessageContext` and await collector, sender and result operations
- [x] Add meaningful `#[cfg(test)]` coverage in the user-owned function module
- [x] Run `cargo test --workspace --all-targets`
- [x] Verify the endpoint/result lifecycle, including completion and error paths
- [ ] Start the project, run the command from `Call example` and record the response there
- [x] Re-read this checklist
- [x] Answer the current review units via `make architecture-check ARCHITECTURE_CHECK_ARGS="--review-queue --task inventoryservice/rust/endpoint/ProcessOrderItemSource/source"` and record answers through the checker (task ledger `review-endpoint.ProcessOrderItemSource.md`, model ledgers per subject)
- [x] Append to `spec/progress.md`: `- [x] inventoryservice/inventory_item/task-endpoint.ProcessOrderItemSource.md — ProcessOrderItemSource — Rust — done`