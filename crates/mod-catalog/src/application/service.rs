use crate::domain::article::{BlueprintEntry, BlueprintRepository};
use shared_kernel::{DomainError, Result};
use std::sync::Arc;

/// Application service orchestrating blueprint catalog use cases.
#[derive(Clone)]
pub struct CatalogService {
    repo: Arc<dyn BlueprintRepository>,
}

impl CatalogService {
    pub fn new(repo: Arc<dyn BlueprintRepository>) -> Self {
        Self { repo }
    }

    pub fn list_blueprints(&self) -> Vec<BlueprintEntry> {
        self.repo.list_all()
    }

    pub fn get_blueprint(&self, slug: &str) -> Result<BlueprintEntry> {
        self.repo
            .find_by_slug(slug)
            .ok_or_else(|| DomainError::NotFound(format!("blueprint '{slug}' not found")))
    }

    pub fn publish_blueprint(
        &self,
        id: &str,
        slug: &str,
        title: &str,
        domain: &str,
    ) -> Result<BlueprintEntry> {
        let entry = BlueprintEntry::new(id, slug, title, domain)?;
        self.repo.save(entry.clone())?;
        Ok(entry)
    }
}
