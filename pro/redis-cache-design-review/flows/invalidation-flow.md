# Invalidation flow

1. List every cached key pattern and the entity it caches.
2. List every write path to that entity: handlers, jobs, consumers, admin scripts.
3. For each path confirm the key is deleted or rewritten after the commit.
4. If a path has no invalidation, add one from `references/invalidation-patterns.md`.
5. Confirm a TTL exists as a safety net.
