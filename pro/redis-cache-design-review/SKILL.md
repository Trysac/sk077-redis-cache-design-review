---
name: redis-cache-design-review
description: "Review source code that uses Redis as a cache: key naming, missing TTLs, invalidation on writes, stampede risk, unbounded keys. Static, offline; no Redis connection. Use when adding Redis caching or chasing stale cached data."
---

# Redis cache design review (Pro)

Covers every rule SK077-R01 to SK077-R06 with scripts, before/after examples, flows and a report template. Static and offline, on the user's own code only.

## Agent flow

1. Locate cache usage (see `flows/review-flow.md`).
2. Run `sh scripts/review-all.sh SRC`; output is `file:line: RULE message`.
3. Group findings by key or key pattern.
4. Fix each rule with the matching before/after in `references/rules.md` and `examples/`.
5. Check every write path with `flows/invalidation-flow.md` and `references/invalidation-patterns.md`.
6. Fill `templates/report.md` and compare with `test-cases/cases.md` when unsure.

## Rules

- SK077-R01 SET without TTL.
- SK077-R02 key without prefix or namespace.
- SK077-R03 key built from unbounded data.
- SK077-R04 database write without deleting or updating the key.
- SK077-R05 get-miss-compute-set without lock or jitter (stampede).
- SK077-R06 KEYS pattern in application code.

The scripts are line based heuristics: confirm every finding by reading the code.
