# Invalidation patterns

- Delete on write: delete the key right after the database commit. Simple, small stale window.
- Write-through: rewrite the key with the new value in the same code path.
- Versioned keys: put a version in the key (`user:v2:ID`) and bump it when the format changes.
- Short TTL as a safety net: always pair any invalidation scheme with a TTL.
- Tag sets: keep a set of keys per entity and delete the set members on write.
- Check every write path: API handler, batch job, admin script, message consumer.
