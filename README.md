# jmin-rs

A small order-preserving JSON minifier written in Rust with only the standard library. It removes insignificant whitespace while validating syntax, including string escapes and numeric forms.

## Usage

cargo run --release -- input.json --out output.json

The output keeps object keys in source order. Omitting --out writes the minified document to standard output.

Run the test suite with `cargo test`.
