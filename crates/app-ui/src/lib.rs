//! Placeholder UI crate for a daimon app.
//!
//! A2UI is the only interface output for daimon-built apps, but the A2UI
//! message schema is deliberately not designed here: it will be fixed as a
//! versioned contract by the interface refactor, and this crate will then
//! emit exactly that contract. Until that contract exists, this crate
//! exposes no message types, no renderer and no schema — only a marker the
//! future implementation will replace.

/// Marker for the future A2UI-emitting UI surface.
///
/// This type carries no A2UI payload. It exists so downstream crates can
/// depend on `app-ui` today without committing to an A2UI schema.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UiPlaceholder;

/// Note describing the pending A2UI contract, shown in template docs.
pub const PENDING_CONTRACT_NOTE: &str =
    "A2UI output is pending the versioned A2UI contract from the interface refactor.";

impl UiPlaceholder {
    /// Creates the placeholder marker.
    pub const fn new() -> Self {
        Self
    }

    /// Returns the note describing the pending A2UI contract.
    pub const fn pending_contract_note(&self) -> &'static str {
        PENDING_CONTRACT_NOTE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_reports_pending_contract() {
        let placeholder = UiPlaceholder::new();
        assert_eq!(placeholder.pending_contract_note(), PENDING_CONTRACT_NOTE);
        assert!(PENDING_CONTRACT_NOTE.contains("A2UI"));
    }
}
