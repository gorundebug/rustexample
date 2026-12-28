# Review: GetInventoryItemData

| Field | Value |
|-------|-------|
| Task | `task-inventory_item.GetInventoryItemData.md` |
| Subject | `inventoryservice/src/internal/functions/inventory_item/get_inventory_item_data.rs` |
| Identity | `inventoryservice/rust/inventoryItem/GetInventoryItemData/operator` |

- [x] SA-MAKER-003 — ok — `inventoryservice/src/internal/functions/inventory_item/get_inventory_item_data.rs:97` "pub async fn make_get_inventory_item_data(" / `inventoryservice/src/internal/functions/inventory_item/get_inventory_item_data.rs:95` "pub struct GetInventoryItemDataDependencies {}" / `inventoryservice/src/internal/functions/inventory_item/get_inventory_item_data.rs:103` "Ok(GetInventoryItemData::default())" — `subject:0b7c1f2ea30c rule:fa40bcf4242b`
- [x] SA-MAKER-005 — ok — `inventoryservice/src/internal/functions/inventory_item/get_inventory_item_data.rs:97` "pub async fn make_get_inventory_item_data(" / `inventoryservice/src/internal/app/makers.generated.rs:66` "make_get_inventory_item_data(context, config, environment, None).await" — `subject:0b7c1f2ea30c rule:dbc8eaff63e2`
- [x] SA-ERROR-002 — ok — `inventoryservice/src/internal/functions/inventory_item/get_inventory_item_data.rs:88` "Err(actual) => available = actual," — `subject:d0f5df286f4b rule:c3948681de40`
- [x] SA-TASK-006 — ok — `inventoryservice/src/internal/functions/inventory_item/get_inventory_item_data.rs:81` "match stock.compare_exchange_weak(" / `inventoryservice/src/internal/functions/inventory_item/get_inventory_item_data.rs:33` "(\"SKU-003\".to_owned(), AtomicI32::new(25))," — "Nothing described is missing: the reservation is atomic, both outcomes carry the described quantity and the initial stock matches. A shortage leaves through the error output and GetInventoryItemError turns it into the final result." — `subject:48e50aa12f5f rule:c2d8f85e0cd8`
