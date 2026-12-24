# Review: SoftDeadline

| Field | Value |
|-------|-------|
| Task | `task-order.SoftDeadline.md` |
| Subject | `orderservice/src/internal/functions/order/soft_deadline.rs` |
| Identity | `orderservice/rust/order/SoftDeadline/operator` |

- [x] SA-MAKER-003 — ok — `orderservice/src/internal/functions/order/soft_deadline.rs:36` "pub async fn make_soft_deadline(" / `orderservice/src/internal/functions/order/soft_deadline.rs:34` "pub struct SoftDeadlineDependencies {}" / `orderservice/src/internal/functions/order/soft_deadline.rs:56` "Ok(SoftDeadline { margin })" — `subject:8712f810316c rule:fa40bcf4242b`
- [x] SA-MAKER-005 — ok — `orderservice/src/internal/functions/order/soft_deadline.rs:36` "pub async fn make_soft_deadline(" / `orderservice/src/internal/app/makers.generated.rs:148` "make_soft_deadline(context, config, environment, None).await" — `subject:8712f810316c rule:dbc8eaff63e2`
- [x] SA-CONFIG-002 — ok — `orderservice/src/internal/functions/order/soft_deadline.rs:50` "verify: move |snapshot: &servicelib::runtime::config::RuntimeConfig| parse(snapshot).map(|_| ())," / `orderservice/src/internal/functions/order/soft_deadline.rs:53` "update.store(duration.as_millis() as u64, std::sync::atomic::Ordering::Relaxed);" — `subject:de6fbe359cb7 rule:ed0acfa3f233`
