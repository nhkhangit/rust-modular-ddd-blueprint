use crate::domain::article::{BlueprintEntry, BlueprintRepository};
use shared_kernel::{DomainError, Result};
use std::sync::RwLock;

/// Thread-safe in-memory repository adapter for zero-DB blueprint testing & demos.
pub struct InMemoryBlueprintRepo {
    items: RwLock<Vec<BlueprintEntry>>,
}

impl InMemoryBlueprintRepo {
    pub fn seeded() -> Self {
        let defaults = vec![
            BlueprintEntry::new(
                "adr-0001",
                "polyglot-modular-ddd",
                "Polyglot Modular DDD with Rust Axum & Python FastAPI",
                "Core Architecture",
            )
            .expect("seed 1"),
            BlueprintEntry::new(
                "adr-0002",
                "unified-jwt-sso",
                "Unified Cookie/JWT SSO Across Five Subdomains",
                "Identity & Security",
            )
            .expect("seed 2"),
        ];
        Self {
            items: RwLock::new(defaults),
        }
    }
}

impl BlueprintRepository for InMemoryBlueprintRepo {
    fn list_all(&self) -> Vec<BlueprintEntry> {
        self.items.read().expect("repo lock").clone()
    }

    fn find_by_slug(&self, slug: &str) -> Option<BlueprintEntry> {
        self.items
            .read()
            .expect("repo lock")
            .iter()
            .find(|item| item.slug == slug)
            .cloned()
    }

    fn save(&self, entry: BlueprintEntry) -> Result<()> {
        let mut guard = self.items.write().expect("repo lock");
        if guard.iter().any(|item| item.slug == entry.slug) {
            return Err(DomainError::Conflict(format!(
                "duplicate slug '{}'",
                entry.slug
            )));
        }
        guard.push(entry);
        Ok(())
    }
}
