// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Authenticated refund memos and provider-neutral operation observations.

mod lifecycle;
mod memo;

pub use lifecycle::{Observation, OperationStatus, ReceiptExpectation};
pub use memo::{REFUND_MEMO_MAGIC, RefundMemo};
