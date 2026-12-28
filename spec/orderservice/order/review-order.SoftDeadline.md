# Review: SoftDeadline

| Field | Value |
|-------|-------|
| Task | `task-order.SoftDeadline.md` |
| Subject | `orderservice/src/internal/functions/order/soft_deadline.rs` |
| Identity | `orderservice/rust/order/SoftDeadline/operator` |

- [x] SA-MAKER-003 — ok — `orderservice/src/internal/functions/order/soft_deadline.rs:58` "pub async fn make_soft_deadline(" / `orderservice/src/internal/functions/order/soft_deadline.rs:56` "pub struct SoftDeadlineDependencies {}" / `orderservice/src/internal/functions/order/soft_deadline.rs:94` "Ok(SoftDeadline { margin })" — `subject:a3a838057beb rule:fa40bcf4242b`
- [x] SA-MAKER-005 — ok — `orderservice/src/internal/functions/order/soft_deadline.rs:58` "pub async fn make_soft_deadline(" / `orderservice/src/internal/app/makers.generated.rs:210` "make_soft_deadline(context, config, environment, None).await" — `subject:a3a838057beb rule:dbc8eaff63e2`
- [x] SA-CONFIG-002 — ok — `orderservice/src/internal/functions/order/soft_deadline.rs:82` "parse(snapshot).map(|_| ())" / `orderservice/src/internal/functions/order/soft_deadline.rs:87` "update.store(" — `subject:a69077dc96a0 rule:ed0acfa3f233`
- [x] SA-TASK-006 — ok — `orderservice/src/internal/functions/order/soft_deadline.rs:32` "context.deadline().map_or(margin, |deadline| {" / `orderservice/src/internal/functions/order/soft_deadline.rs:35` ".saturating_sub(margin)" — "Nothing described is missing: the delay ends the configured duration before the deadline, is that duration without a deadline and is never negative. Not mentioned: a failed delay is logged and the order is dropped." — `subject:2116da384bf6 rule:c2d8f85e0cd8`
