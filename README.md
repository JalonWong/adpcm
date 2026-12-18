# ADPCM Audio Codec

A lightweight, `no_std`-compatible implementation of IMA ADPCM audio encoder and decoder in Rust.

## Usage
Encode:
```rust
let input = vec![0; 8];
let mut output = vec![0; input.len().div_ceil(2)];

let mut encoder = adpcm::Encoder::new();
let len = encoder.encode(&input, &mut output);

output.truncate(len);
```

Decode:
```rust
let input = vec![0; 8];
let mut output = vec![0; input.len() * 2];

let mut decoder = adpcm::Decoder::new();
let len = decoder.decode(&input, &mut output);

output.truncate(len);
```
