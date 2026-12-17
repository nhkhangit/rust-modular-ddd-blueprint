//! Shared Kernel primitives used across independent Bounded Contexts.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Strongly-typed identifier wrapper to prevent cross-entity ID mixups.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntityId(String);

impl EntityId {
    pub fn new(raw: impl Into<String>) -> Result<Self> {
        let value = raw.into().trim().to_string();
        if value.is_empty() {
            return Err(DomainError::Validation("entity id cannot be empty".into()));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Metadata reported by each enabled module to the composition root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleDescriptor {
    pub name: &'static str,
    pub bounded_context: &'static str,
    pub version: &'static str,
}

/// Uniform domain error surface across modules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DomainError {
    Validation(String),
    NotFound(String),
    Conflict(String),
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Validation(msg) => write!(f, "validation error: {msg}"),
            Self::NotFound(msg) => write!(f, "not found: {msg}"),
            Self::Conflict(msg) => write!(f, "conflict: {msg}"),
        }
    }
}

impl std::error::Error for DomainError {}

pub type Result<T> = std::result::Result<T, DomainError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entity_id_rejects_blank() {
        assert!(EntityId::new("   ").is_err());
        let id = EntityId::new("adr-0001").expect("valid id");
        assert_eq!(id.as_str(), "adr-0001");
    }
}
