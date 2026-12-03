# Full checks R01-R06 for one file. Line based and heuristic; prints file:line: RULE message.
function words(text,   pos) {
  while (match(text, /[a-z0-9][A-Z]/)) {
    pos = RSTART
    text = substr(text, 1, pos) " " substr(text, pos + 1)
  }
  return " " tolower(text) " "
}
function blank(text) {
  gsub(/"[^"]*"/, "\"\"", text)
  gsub(/'[^']*'/, "''", text)
  return text
}
function emit(rule, num, text) {
  printf "%s:%d: %s %s\n", FILENAME, num, rule, text
  found = 1
}
function near(first, last, pattern,   k, hit) {
  hit = 0
  if (first < 1) first = 1
  if (last > count) last = count
  for (k = first; k <= last; k++) {
    if (words(blank(lines[k])) ~ pattern) hit = 1
  }
  return hit
}
BEGIN { cache = "(redis|cache|rdb|jedis)[a-z0-9_]*\\." }
{
  lines[FNR] = $0
  count = FNR
  if (tolower($0) ~ /redis|cache/) mentions = 1
}
END {
  for (n = 1; n <= count; n++) {
    text = lines[n]
    if (text ~ /^[ \t]*(\/\/|\*|\/\*|#)/) continue
    low = tolower(text)
    if (low ~ (cache "keys\\([ \t]*[\"'`][^\"'`]*\\*") || low ~ /["'`]keys [^"'`]*\*/) {
      emit("SK077-R06", n, "KEYS pattern in application code")
    }
    if (low ~ (cache "(set|setnx|stringset)\\(")) {
      ahead = words(text " " lines[n + 1])
      if (ahead !~ /[^a-z0-9_](ex|px|exat|pxat|keepttl)[^a-z0-9_]/ && ahead !~ /ttl|expir|timeout|duration|seconds|minutes|hours|time[^a-z0-9_]/) {
        emit("SK077-R01", n, "SET without a TTL (EX/PX/EXPIRE)")
      }
    }
    if (low ~ (cache "(set|setnx|setex|get|del|delete|stringset|stringget)\\(")) {
      if (match(text, /\([ \t]*(ctx,[ \t]*)?["'`][^"'`]*/)) {
        lit = substr(text, RSTART, RLENGTH)
        sub(/^[^"'`]*["'`]/, "", lit)
        if (index(lit, ":") < 2) emit("SK077-R02", n, "cache key without prefix or namespace")
      }
      code = blank(text)
      if (match(tolower(code), (cache "[a-z]+\\("))) {
        code = substr(code, RSTART + RLENGTH)
        if (words(code) ~ /[^a-z0-9_](query|querystring|url|uri|href|body|payload)[^a-z0-9_]/) {
          emit("SK077-R03", n, "cache key built from unbounded data")
        }
      }
    }
    if (mentions && low ~ /["'`][ \t]*(update[ \t]+[a-z0-9_."]+[ \t]+set|insert[ \t]+into|delete[ \t]+from)/) {
      if (!near(n - 15, n + 15, (cache "(del|delete|unlink|expire|set|setex)\\(")) && !near(n - 15, n + 15, /[^a-z0-9_](invalidate|evict|purge|bust)[^a-z0-9_]/)) {
        emit("SK077-R04", n, "database write without invalidating the cached key")
      }
    }
    if (low ~ (cache "(get|stringget)\\(")) {
      for (m = n; m <= n + 12 && m <= count; m++) {
        if (tolower(lines[m]) ~ (cache "(set|setex|stringset)\\(")) {
          if (!near(n - 8, m + 8, /[^a-z0-9_](lock|mutex|setnx|singleflight|semaphore|jitter|random|rand|stale|revalidate|swr|coalesce|acquire|redlock|lease|nx)[^a-z0-9_]/)) {
            emit("SK077-R05", n, "get-miss-compute-set without lock or jitter")
          }
          break
        }
      }
    }
  }
  exit found + 0
}
