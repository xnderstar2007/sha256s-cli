# sha256s-cli

Streaming SHA-256 for files and standard input. Bytes move through a
`BufReader` in fixed-size chunks, so a multi-gigabyte CSV export never has to
fit in memory.

```
cargo run --release -- export.csv --chunk 65536
cargo run --release -- --chunk 4096 < export.csv
```

Output is `hash  path`, the same layout `sha256sum` prints.

```
$ cargo run --quiet -- README.md
3d1f0a...  README.md
```

Run the suite with `cargo test`.
