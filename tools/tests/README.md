# Tools System Test Suite

## Run everything

From the repository root:

```sh
sh tools/tests/run-all-tests.sh
```

The runner executes the checks in this order and stops at the first failure:

1. Registry metadata validation
2. Registry positive/negative contract tests
3. Environment Report smoke tests
4. Runtime Compatibility Probe tests (marker handling, privacy, capability report shape, CLI behavior)
5. Go Runner wrapper tests (uses a mock `go` executable; does not compile Go code)
6. JSON Utility tests (valid/invalid JSON, stdin, source immutability, bounded 10 MiB input)
7. Read-only File Inspector tests (metadata, bounded preview, binary/symlink/directory rejection)
8. Read-only Directory Listing tests (sorting, entry types, bounded output and bounded scanning, symlink target rejection)
9. Read-only File Name Search tests (case-insensitive matching, bounded results, symlink classification, non-recursive behavior)
10. Read-only File Extension Analyzer tests (extension grouping, case normalization, dotfiles, symlink exclusion, non-recursion)
11. Read-only File Size Analyzer tests (size ordering, byte totals, bounded results, symlink exclusion, non-recursion)
12. Read-only Permission Auditor tests (permission reporting, writable-bit detection, symlink handling, non-recursion)
13. Read-only SHA-256 File Hasher tests (known digest, multi-chunk streaming, symlink/directory/missing-file rejection)
14. Read-only File Line Counter tests (empty files, newline handling, multi-chunk streaming, symlink/directory/missing-file rejection, source immutability)
15. Read-only Empty File Report tests (zero-byte filtering, non-recursion, symlink handling, invalid limit and target rejection)
16. Read-only Hidden Entry Report tests (hidden file/directory classification, non-recursion, symlink exclusion, bounded results and invalid target rejection)
17. Read-only Symbolic Link Entry Report tests (file/directory/broken link identification, no target disclosure, non-recursion, bounded results and invalid target rejection)
18. Read-only File Modification-Time Report tests (UTC timestamp formatting and ordering, result limits, symlink exclusion, non-recursion, and invalid target rejection)
19. Read-only Directory Entry Counter tests (entry classification, symlink counting without target traversal, empty directories, and invalid targets)
20. Read-only Text Encoding Probe tests (UTF-8 and UTF-16 BOM recognition, UTF-8 sample validation, binary-like markers, bounded reads, and invalid targets)

## Requirements

- POSIX-compatible `sh`
- Python 3
- Standard POSIX utilities used by the test scripts (`grep`, `cmp`, `mktemp`)

No network access, Android device, root access, or installed Go toolchain is required for this standalone suite.

## What the suite does not prove

- It does not run Android Gradle unit tests or instrumentation tests.
- It does not verify the Android Tool Manager adapter or terminal dispatcher integration.
- The Go Runner test uses a mock executable; it does not validate a real Go installation.
- Host POSIX success does not guarantee compatibility with every Android/PRoot environment.
- Registry contract tests use the checked-out registry and its declared entrypoint files; they are not a security audit.

GitHub Actions runs the standalone suite on Python 3.8, 3.12, and 3.13. Android Tool Manager JVM tests are run separately by `.github/workflows/android-unit-tests.yml`. Run device-specific tests separately before declaring on-device integration complete.
