# Rust Modular DDD Blueprint (Axum + Cargo Feature Flags)

[![Rust Modular DDD CI](https://github.com/nhkhangit/rust-modular-ddd-blueprint/actions/workflows/rust-ci.yml/badge.svg)](https://github.com/nhkhangit/rust-modular-ddd-blueprint/actions/workflows/rust-ci.yml)
[![Geometal Portal](https://img.shields.io/badge/Architecture-geometal.store-0284c7?style=flat-square)](https://geometal.store)

A clean, zero-secret reference architecture demonstrating **Plug-and-Play Modular DDD in Rust** using **Axum**, **Tokio**, and **Cargo Feature Flags** — designed by **Khang Nguyen** (*Solution Architect, Geometal*).

---

## Can the catalog stay in the monolith?

A local [paired k6 experiment and read cutover](bench/README.md) compares lookup speed, CPU and memory for 10,000 articles. Rehearse how to block promotion of a stale reader, roll back on a process failure and rebuild the missing copy.

## Bounded Context Architecture

```mermaid
flowchart TB
    Root["app-server\n(Composition Root + Feature Flags)"]
    SK["shared-kernel\n(EntityId · DomainError · ModuleDescriptor)"]

    subgraph ModCatalog["mod-catalog (Optional Feature: catalog)"]
        I["interfaces/http.rs (Axum Router)"]
        A["application/service.rs (CatalogService)"]
        D["domain/article.rs (BlueprintEntry + Port)"]
        Inf["infrastructure/in_memory_repo.rs"]
        I --> A --> D
        Inf -. implements .-> D
    end

    Root -->|"#[cfg(feature = 'catalog')]"| I
    ModCatalog --> SK
    Root --> SK
```

The `catalog` feature controls which code ships in the binary. Moving that module into a separate service also changes how calls fail and how releases roll out. Explore that decision in the [modular monolith and service extraction case study (Vietnamese)](https://arch.geometal.store/blueprints/modular-monolith-ddd-strangler-fig-vs-service-mesh).

## Plug-and-Play Verification Matrix

Any bounded context can be disabled at compile time without breaking the composition root:

```bash
# 1. Run full workspace with all modules enabled
cargo test --workspace

# 2. Compile composition root with zero domain modules (core kernel only)
cargo check -p app-server --no-default-features

# 3. Compile with specific module enabled
cargo check -p app-server --no-default-features --features catalog
```

## Endpoints (When `catalog` Feature Enabled)

| Method | Path | Purpose |
| :---: | :--- | :--- |
| `GET` | `/health` | Returns server status and count of enabled bounded contexts |
| `GET` | `/metrics` | Prometheus counters and duration histograms by route template |
| `GET` | `/modules` | Lists active module descriptors |
| `GET` | `/api/v1/catalog/articles` | Lists seeded architecture blueprints |
| `GET` | `/api/v1/catalog/articles/:slug` | Fetches a blueprint by slug |
| `POST` | `/api/v1/catalog/articles` | Publishes a new validated blueprint |
