# trysac-redis-cache-design-review

Static, offline review of source code that uses Redis as a cache: key naming, missing TTLs,
invalidation on writes, stampede risk and unbounded keys. It never connects to Redis, never
reads the environment and never runs the analysed code. Go, Java, JS/TS, C# and Rust sources
are recognised by their call patterns.

## Install

```text
cargo install --path .
```

This installs the `cachereview` binary. The agent skill lives in `skill/redis-cache-design-review/`.

## Usage

```text
cachereview scan DIR [--format json|md]
```

Example run on the dirty test fixtures (inert samples, never executed):

```text
$ cachereview scan tests/fixtures/dirty --format md
# Redis cache design review

Scanned 3 files (0 skipped). 7 findings.

- `app.js:4` **SK077-R01** SET without a TTL (EX/PX/EXPIRE): the key never expires
- `app.js:4` **SK077-R02** Cache key has no prefix or namespace (expected something like user:ID)
- `app.js:5` **SK077-R06** KEYS pattern in application code blocks Redis: use SCAN or an index set
- `search.js:3` **SK077-R03** Cache key is built from unbounded data (query string, URL or body)
- `search.js:3` **SK077-R05** Get-miss-compute-set without lock, jitter or stale-while-revalidate
- `search.js:6` **SK077-R03** Cache key is built from unbounded data (query string, URL or body)
- `store.js:4` **SK077-R04** Database write without deleting or updating the cached key nearby
```

The default format is `json`. Output is deterministic: the same input gives the same bytes.

## Rules

| Id | Finds |
|---|---|
| SK077-R01 | SET without TTL (EX/PX/EXPIRE) |
| SK077-R02 | key without prefix or namespace |
| SK077-R03 | key built from unbounded data |
| SK077-R04 | database write without touching the cached key |
| SK077-R05 | get-miss-compute-set without lock or jitter |
| SK077-R06 | `KEYS *` in application code |

The rules are heuristics with documented limits: see `docs/rules.md` and `docs/usage.md`.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | no findings |
| 1 | findings reported |
| 2 | usage error (bad command, flag, format or unreadable directory) |
