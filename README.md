# string-manipulation

A CLI tool to perform common string operations: case conversion, search, reverse, remove, and replace.

Summary

- Interactive menu-driven CLI for string manipulations.
- Options include changing case, finding a word, reversing the string, removing a word, and replacing a word.

Build

```powershell
cargo build --release
```

Run

```powershell
cargo run --release
```

Notes / Next steps

- Fix a few logic bugs (e.g., some functions attempt to mutate immutable strings or use incorrect method names) — see the code comments and consider adding unit tests.
- Replace manual argument parsing with `clap` for future CLI expansions.

License

MIT — see LICENSE file.
