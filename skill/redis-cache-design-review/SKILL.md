---
name: redis-cache-design-review
description: "Review source code that uses Redis as a cache: key naming, missing TTLs, invalidation on writes, stampede risk, unbounded keys. Static, offline; no Redis connection. Use when adding Redis caching or chasing stale cached data."
metadata:
  version: "1.0.0"
---

# Redis cache design review (Lite)

Review the user's own code for Redis cache design mistakes. Everything is static and offline.

## When to use

- Code with SET/GET/DEL on a Redis client.
- The user asks to add caching, or reports stale data after an update, or a cache stampede.

## When NOT to use

- Redis server operations (memory policy, persistence, cluster sizing): the review reads application code and never connects.
- Redis used as a queue or primary datastore: the rules target cache usage.
- Cache keys that mix tenants in a Java SaaS: use multitenant-saas-isolation-review for that leak.
- Database query tuning behind the cache: use postgres-explain-review or mysql-explain-tuning.
- Retries and timeouts on the Redis client: use resilience-review.

## Agent flow

1. Locate cache usage in the code (grep for redis, cache, jedis, rdb).
2. Run `sh scripts/review.sh SRC` (it needs only sh, find, sort and awk).
3. Group findings by key or key pattern.
4. Propose a TTL with jitter, locking or stale-while-revalidate.
5. Check invalidation on every write path by hand (see `references/checklist.md`).
6. Write a short Markdown report.

## Rules covered by the Lite scripts

- SK077-R01: SET without TTL.
- SK077-R02: key without prefix or namespace.
- SK077-R06: KEYS pattern in application code.

Output is `file:line: RULE message`; exit 0 no findings, 1 findings, 2 usage error.
The checks are line based: a SET split over several lines is not checked. Rules R03 to R05 are
reviewed by hand with the checklist.
