use serde::{Deserialize, Serialize};
use shared_kernel::{DomainError, EntityId, Result};

/// Aggregate Root representing a published architecture blueprint or ADR summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlueprintEntry {
    pub id: EntityId,
    pub slug: String,
    pub title: String,
    pub domain: String,
}

impl BlueprintEntry {
    pub fn new(id: &str, slug: &str, title: &str, domain: &str) -> Result<Self> {
        let entity_id = EntityId::new(id)?;
        let clean_slug = slug.trim().to_lowercase();
        let clean_title = title.trim().to_string();
        let clean_domain = domain.trim().to_string();

        if clean_slug.is_empty() || clean_slug.contains(' ') {
            return Err(DomainError::Validation(
                "slug must be non-empty kebab-case".into(),
            ));
        }
        if clean_title.is_empty() {
            return Err(DomainError::Validation("title cannot be empty".into()));
        }

        Ok(Self {
            id: entity_id,
            slug: clean_slug,
            title: clean_title,
            domain: clean_domain,
        })
    }
}

/// Repository port owned by the domain layer (Dependency Inversion).
pub trait BlueprintRepository: Send + Sync {
    fn list_all(&self) -> Vec<BlueprintEntry>;
    fn find_by_slug(&self, slug: &str) -> Option<BlueprintEntry>;
    fn save(&self, entry: BlueprintEntry) -> Result<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_slug_with_spaces() {
        let res = BlueprintEntry::new("1", "bad slug", "Title", "Core");
        assert!(matches!(res, Err(DomainError::Validation(_))));
    }
}
