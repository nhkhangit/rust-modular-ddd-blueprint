//! Architecture Blueprint Catalog Bounded Context (4-Layer Modular DDD).

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

use shared_kernel::ModuleDescriptor;

pub const DESCRIPTOR: ModuleDescriptor = ModuleDescriptor {
    name: "mod-catalog",
    bounded_context: "ArchitectureBlueprintCatalog",
    version: "0.1.0",
};
