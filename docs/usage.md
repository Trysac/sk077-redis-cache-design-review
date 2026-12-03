# Usage

```text
cachereview scan DIR [--format json|md]
cachereview --help
```

- `DIR`: a directory of Go, Java, JavaScript/TypeScript, C# or Rust sources (`.go .java .js .jsx .ts .tsx .mjs .cjs .cs .rs`).
- `--format json|md` (also `--format=md`): output format, default `json`.

## Scope and limits

- Hidden directories and `node_modules`, `vendor`, `target`, `dist`, `build`, `obj` are skipped; symlinks are not followed.
- At most 5000 files of at most 1 MiB each are analysed and directories deeper than 32 levels are skipped. Skipped items are counted in `files_skipped`; they never abort the scan.
- The tool makes no network connection, reads no environment variable and executes no analysed code.

## JSON shape

```text
{"tool":"cachereview","files_scanned":N,"files_skipped":N,"findings":[{"rule":"SK077-R01","file":"a.js","line":4,"message":"..."}]}
```

Findings are ordered by file, line and rule, so two runs on the same input are byte-identical.

## Exit codes

- `0`: no findings.
- `1`: at least one finding.
- `2`: usage error (missing command, unknown flag or format, extra argument, unreadable directory).
