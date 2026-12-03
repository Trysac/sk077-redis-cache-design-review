# Token-based heuristics over masked source for Redis cache review

Status: accepted (generated, pending human review)

## Context

A first attempt matched substrings on every .get/.set call in files that mention redis. That produced false positives on unrelated receivers (config.get, map.set), on literal key text and on identifiers such as block or purity, and aborted whole scans on large trees.

## Decision

Mask comments and string literals first, then find method calls only on receivers named like a cache client. Parse call arguments across lines, split key arguments into literal text and code, and match rule words as whole camelCase-aware words. Windows around calls bound the R04 and R05 heuristics. Dependency directories are skipped and file count, size and depth limits skip items with a counter instead of aborting. Standard library only.

## Consequences

False positives drop and the limits are documented per rule in docs/rules.md. Cache clients with unrelated variable names, helper-built keys and cross-file invalidation are not seen. The binary is the auto-discovered src/bin/cachereview.rs because Cargo.toml is factory-owned.
