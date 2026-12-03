# Review flow

1. Find cache usage: search for redis, cache, jedis, rdb in the source tree.
2. Run `sh scripts/review-all.sh SRC` and keep the output.
3. Group findings by key or key pattern (`user:*`, `search:*`).
4. For each group pick the fix from `references/rules.md`.
5. Re-run the script until it exits 0, then review invalidation with `flows/invalidation-flow.md`.
6. Fill `templates/report.md`.
