use crate::domain::article::{BlueprintEntry, BlueprintRepository};
use shared_kernel::{DomainError, Result};
use std::collections::HashMap;
use std::sync::RwLock;

// Both structures change under a single write lock. Reads keep publication order.
struct Catalog {
    entries: Vec<BlueprintEntry>,
    positions: HashMap<String, usize>,
}

/// Thread-safe in-memory repository adapter for zero-DB blueprint testing & demos.
pub struct InMemoryBlueprintRepo {
    items: RwLock<Catalog>,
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
        let positions = defaults
            .iter()
            .enumerate()
            .map(|(i, entry)| (entry.slug.clone(), i))
            .collect();
        Self {
            items: RwLock::new(Catalog {
                entries: defaults,
                positions,
            }),
        }
    }
}

impl BlueprintRepository for InMemoryBlueprintRepo {
    fn list_all(&self) -> Vec<BlueprintEntry> {
        self.items.read().expect("repo lock").entries.clone()
    }

    fn find_by_slug(&self, slug: &str) -> Option<BlueprintEntry> {
        let catalog = self.items.read().expect("repo lock");
        catalog
            .positions
            .get(slug)
            .map(|&i| catalog.entries[i].clone())
    }

    fn save(&self, entry: BlueprintEntry) -> Result<()> {
        let mut guard = self.items.write().expect("repo lock");
        if guard.positions.contains_key(&entry.slug) {
            return Err(DomainError::Conflict(format!(
                "duplicate slug '{}'",
                entry.slug
            )));
        }
        let position = guard.entries.len();
        guard.positions.insert(entry.slug.clone(), position);
        guard.entries.push(entry);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent_publishes_keep_a_single_indexed_entry() {
        let repo = InMemoryBlueprintRepo::seeded();
        let original = repo.list_all();
        let entry = BlueprintEntry::new("3", "ONE", "New", "Concurrency").unwrap();
        std::thread::scope(|s| {
            let publish = || repo.save(entry.clone());
            let first = s.spawn(publish);
            let second = s.spawn(publish);
            let results = [first.join().unwrap(), second.join().unwrap()];
            assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
            assert_eq!(
                results
                    .iter()
                    .filter(|r| matches!(r, Err(DomainError::Conflict(_))))
                    .count(),
                1
            );
        });
        assert_eq!(repo.find_by_slug("one"), Some(entry.clone()));
        let mut expected = original;
        expected.push(entry);
        assert_eq!(repo.list_all(), expected);
    }
}
