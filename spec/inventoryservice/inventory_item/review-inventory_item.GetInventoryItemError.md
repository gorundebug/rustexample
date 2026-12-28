# Review: GetInventoryItemError

| Field | Value |
|-------|-------|
| Task | `task-inventory_item.GetInventoryItemError.md` |
| Subject | `inventoryservice/src/internal/functions/inventory_item/get_inventory_item_error.rs` |
| Identity | `inventoryservice/rust/inventoryItem/GetInventoryItemError/operator` |

- [x] SA-MAKER-003 — ok — `inventoryservice/src/internal/functions/inventory_item/get_inventory_item_error.rs:48` "pub async fn make_get_inventory_item_error(" / `inventoryservice/src/internal/functions/inventory_item/get_inventory_item_error.rs:46` "pub struct GetInventoryItemErrorDependencies {}" / `inventoryservice/src/internal/functions/inventory_item/get_inventory_item_error.rs:54` "Ok(GetInventoryItemError)" — `subject:6c8888d5d34a rule:fa40bcf4242b`
- [x] SA-MAKER-005 — ok — `inventoryservice/src/internal/functions/inventory_item/get_inventory_item_error.rs:48` "pub async fn make_get_inventory_item_error(" / `inventoryservice/src/internal/app/makers.generated.rs:79` "make_get_inventory_item_error(context, config, environment, None).await" — `subject:6c8888d5d34a rule:dbc8eaff63e2`
- [x] SA-TASK-006 — ok — `inventoryservice/src/internal/functions/inventory_item/get_inventory_item_error.rs:36` "status: \"OUT_OF_STOCK\".to_owned()," / `inventoryservice/src/internal/functions/inventory_item/get_inventory_item_error.rs:38` "error: \"inventory is out of stock\".to_owned()," — "Nothing described is missing: identity, quantities, price, status and message are filled. The description promised to preserve a failure message that the input does not have; it was corrected in the model." — `subject:397646296d23 rule:c2d8f85e0cd8`
