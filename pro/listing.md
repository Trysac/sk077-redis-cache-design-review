# Listing

## Title

Redis cache design review (Pro)

## Short description

Catch missing TTLs, unnamespaced or unbounded keys, missing invalidation, stampede risk and KEYS in your Redis cache code. Static and offline.

## Long description

Review source code that uses Redis as a cache. The Pro pack covers six rules (SET without TTL, key without namespace, unbounded key cardinality, database write without invalidation, get-miss-compute-set stampede, KEYS in application code) with POSIX scripts, before/after examples, step-by-step flows, test cases and a Markdown report template. Works on Go, Java, JavaScript/TypeScript, C# and Rust call patterns. Defensive use on your own code only.

## Category

Developer tools

## Price

USD 9

## Permissions

Reads the source files of the directory you point it at. Writes nothing except the report you ask the agent to produce. No network access, no environment variable reads.

## Limitations

- Heuristic, line-window based checks: confirm each finding in the code.
- Does not connect to Redis, measure hit ratio, size memory or cover Redis Cluster.
- Cache clients must be named with redis, cache, rdb or jedis to be recognised.

## Tags

redis, cache, ttl, stampede, invalidation, code review, static analysis
