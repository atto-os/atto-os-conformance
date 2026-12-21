//! Evidence receipts: closed outcome set with admission rules.

use crate::evidence::EvidenceClass;

/// Closed outcome set. There is no "maybe" and no "skipped-but-ok".
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    Pass,
    Fail,
    Unsupported,
    NotExecuted,
}

/// Why a receipt was rejected at construction time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReceiptError {
    /// A PASS receipt must name at least one executed test/assertion.
    PassRequiresNonzeroExecuted,
}

impl core::fmt::Display for ReceiptError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ReceiptError::PassRequiresNonzeroExecuted => {
                write!(f, "Pass requires at least one executed test")
            }
        }
    }
}

/// A receipt binds one outcome to one artifact in one evidence class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub artifact: String,
    pub gate: String,
    pub outcome: Outcome,
    /// Number of tests/assertions actually executed. Meaningful for every
    /// outcome; required to be nonzero for `Pass`.
    pub executed: u64,
    pub class: EvidenceClass,
}

impl Receipt {
    pub fn new(
        artifact: impl Into<String>,
        gate: impl Into<String>,
        outcome: Outcome,
        executed: u64,
        class: EvidenceClass,
    ) -> Result<Self, ReceiptError> {
        let receipt = Self {
            artifact: artifact.into(),
            gate: gate.into(),
            outcome,
            executed,
            class,
        };
        receipt.validate()?;
        Ok(receipt)
    }

    /// Admission rule for a single receipt. Only `Pass` is checked: an empty
    /// job is NOT_EXECUTED, never a silent PASS.
    pub fn validate(&self) -> Result<(), ReceiptError> {
        match self.outcome {
            Outcome::Pass if self.executed == 0 => {
                Err(ReceiptError::PassRequiresNonzeroExecuted)
            }
            _ => Ok(()),
        }
    }

    /// True when this receipt would admit its gate on its own.
    pub fn admits(&self) -> bool {
        self.outcome == Outcome::Pass && self.executed > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn receipt(outcome: Outcome, executed: u64) -> Receipt {
        Receipt::new("attos-simulator", "des-ordering", outcome, executed, EvidenceClass::Host)
            .unwrap()
    }

    #[test]
    fn pass_with_executed_tests_admits() {
        assert!(receipt(Outcome::Pass, 12).admits());
    }

    #[test]
    fn pass_with_zero_executed_is_rejected() {
        let err =
            Receipt::new("a", "g", Outcome::Pass, 0, EvidenceClass::Host).unwrap_err();
        assert_eq!(err, ReceiptError::PassRequiresNonzeroExecuted);
    }

    #[test]
    fn fail_and_unsupported_never_admit_even_with_executed_tests() {
        assert!(!receipt(Outcome::Fail, 9).admits());
        assert!(!receipt(Outcome::Unsupported, 9).admits());
    }

    #[test]
    fn not_executed_is_its_own_outcome_not_pass() {
        let r = receipt(Outcome::NotExecuted, 0);
        assert_eq!(r.outcome, Outcome::NotExecuted);
        assert!(!r.admits());
        assert!(r.validate().is_ok());
    }
}