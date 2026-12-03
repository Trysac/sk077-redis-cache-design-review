# Lite checks: R01 (SET without TTL), R02 (key without namespace), R06 (KEYS pattern).
# Line based and heuristic. Prints file:line: RULE message, exits 1 when something is found.
function emit(rule, text) {
  printf "%s:%d: %s %s\n", FILENAME, FNR, rule, text
  found = 1
}
BEGIN { cache = "(redis|cache|rdb|jedis)[a-z0-9_]*\\." }
{
  if ($0 ~ /^[ \t]*(\/\/|\*|\/\*|#)/) next
  low = tolower($0)
  if (low ~ (cache "keys\\([ \t]*[\"'`][^\"'`]*\\*") || low ~ /["'`]keys [^"'`]*\*/) {
    emit("SK077-R06", "KEYS pattern in application code: use SCAN or an index set")
  }
  if (low ~ (cache "(set|setnx|stringset)\\(") && low ~ /\)[ \t;]*$/) {
    if (low !~ /[^a-z0-9_](ex|px|exat|pxat)[^a-z0-9_]/ && low !~ /ttl|expir|timeout|duration|seconds|minutes|hours|time\./) {
      emit("SK077-R01", "SET without a TTL (EX/PX/EXPIRE)")
    }
  }
  if (low ~ (cache "(set|setnx|setex|get|del|delete|stringset|stringget)\\(")) {
    if (match($0, /\([ \t]*(ctx,[ \t]*)?["'`][^"'`]*/)) {
      lit = substr($0, RSTART, RLENGTH)
      sub(/^[^"'`]*["'`]/, "", lit)
      if (index(lit, ":") < 2) emit("SK077-R02", "cache key without prefix or namespace")
    }
  }
}
END { exit found + 0 }
