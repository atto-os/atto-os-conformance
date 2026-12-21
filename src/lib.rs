//! `attos-conformance` — evidence receipts and admission.
//!
//! Domain model from `docs/admission.md`:
//!
//! - Outcomes are closed: PASS, FAIL, UNSUPPORTED, NOT_EXECUTED.
//! - PASS requires nonzero executed assertions on the named artifact.
//! - Empty CI jobs are NOT_EXECUTED, not PASS.
//! - Host-only, bounded model, QEMU guest and physical hardware results are
//!   different evidence classes; a result in one class never substitutes for
//!   another.
//! - A report aggregates receipts per gate and admits only when every
//!   required gate holds a valid PASS.
//!
//! Zero external dependencies; std only.

pub mod evidence;
pub mod receipt;
pub mod report;

pub use evidence::EvidenceClass;
pub use receipt::{Outcome, Receipt, ReceiptError};
pub use report::{Report, Verdict};