# Rules

All rules are static heuristics. A call is considered a cache call only when its receiver name contains `redis` or `cache`, or is `rdb`, `jedis`, `lettuce` or `valkey` (for example `redis.get`, `this.cacheClient.set`, `rdb.Set`). Calls on other receivers (`config.get`, `map.set`) are ignored, as are comments and string contents. A cache client held in a variable with another name is not seen.

## SK077-R01 SET without TTL

- What: a `set`, `setnx` or `StringSet` call without a TTL.
- Why: keys without expiry grow memory without bound and serve stale data forever.
- Fix: pass `EX`/`PX`, use `SETEX`, or call `EXPIRE` right after.
- Caveat: the call may span lines; a TTL word (`ex`, `ttl`, `timeout`, `duration`, `time`, ...), a positive number after the value, or an `expire` call within 5 lines counts as a TTL. A TTL set by a wrapper function is not seen.

## SK077-R02 key without prefix or namespace

- What: a key written as a literal, format or template whose first literal has no `:` after a non-empty prefix (`"u" + id`).
- Why: colliding or unreadable keys across features.
- Fix: `"user:" + id`.
- Caveat: keys held in variables or built by helper functions are not judged.

## SK077-R03 unbounded key cardinality

- What: the code part of the key mentions a whole `query`, `querystring`, `url`, `uri`, `href`, `body`, `payload` or `stringify` word.
- Why: every distinct value creates a new key.
- Fix: key on bounded identifiers (ids, enums, normalised parameters) or hash an allow-listed subset.
- Caveat: literal text is ignored; only whole words match (camelCase aware). A variable named `query` that is bounded is still reported.

## SK077-R04 database write without invalidation

- What: an SQL `UPDATE ... SET`, `INSERT INTO`, `DELETE FROM` literal, or `updateOne`, `updateMany`, `deleteOne`, `deleteMany`, `findByIdAndUpdate`, `findOneAndUpdate`, in a file that mentions redis or cache, with no cache write, delete or expire call and no invalidate/evict/purge/bust word within 15 lines.
- Why: readers keep serving the old value.
- Fix: delete or rewrite the cached key in the same write path.
- Caveat: invalidation done in another function or file is not seen; files that do not mention redis or cache are not checked.

## SK077-R05 stampede

- What: a cache read followed within 12 lines by a cache write on the same receiver, with none of the whole words lock, mutex, setnx, nx, singleflight, semaphore, jitter, random, rand, stale, revalidate, swr, coalesce, acquire, redlock, lease, synchronized, once within 8 lines around.
- Why: when a hot key expires, every caller recomputes at once.
- Fix: take a lock or single-flight, add TTL jitter, or serve stale while revalidating.
- Caveat: guard words are whole words, so `block` or `clock` do not count; a get and a set of unrelated keys in the same window are paired.

## SK077-R06 KEYS in application code

- What: `keys` on a cache receiver with a `*` literal, or a quoted `KEYS pattern` command.
- Why: `KEYS` is O(N) and blocks Redis.
- Fix: use `SCAN` or maintain an index set.
- Caveat: `keys(pattern)` with a variable pattern is not reported.
