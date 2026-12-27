# array-unique-port

Rust port of [array-unique 0.3.2](https://github.com/jonschlinkert/array-unique/tree/5dd2bcce28a0bb1e02d163003a775d6982675012).
Use `unique` for an in-place operation and `unique_immutable` for a copy.
Both preserve the order of first occurrences. Equality follows Rust's
`PartialEq`. For identity-based equality, supply a type that implements
identity comparison.

Run `cargo test --locked --offline`. See [LICENSE](LICENSE) for attribution.
