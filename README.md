# pnorm-cli

Lexical path normalizer for command-line tools. It collapses `.` and `..` segments, repeated slashes, and trailing separators, and returns a typed error when a path climbs above its starting point.

```sh
cargo run --quiet --bin pnorm -- ./a/../b//c
```

```text
b/c
```

Exit codes: `0` on success, `1` for traversal or empty paths, `2` for usage errors.
