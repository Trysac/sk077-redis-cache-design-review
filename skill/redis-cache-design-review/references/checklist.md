# Redis cache checklist

1. Every SET has a TTL (EX/PX, SETEX or EXPIRE). Prefer a TTL with jitter.
2. Every key starts with a namespace such as `user:` and a version when the format can change.
3. Keys are built only from bounded data (ids, enums); never from a full query string, URL or body.
4. Every write path to the database deletes or rewrites the cached key.
5. A get-miss-compute-set flow has a lock, single-flight, TTL jitter or stale-while-revalidate.
6. No `KEYS *` in application code; use SCAN or an index set.
