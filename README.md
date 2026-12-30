# ADPCM Audio Codec

[![CI](https://github.com/jalonwong/adpcm/workflows/CI/badge.svg)](https://github.com/jalonwong/adpcm/actions)
[![Crates.io](https://img.shields.io/crates/v/adpcm.svg)](https://crates.io/crates/adpcm)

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

### Executable
You can also install and use it as a tool to convert files between WAV and ADPCM.
```sh
Options:
  -d, --decode <DECODE>  Decode input file path
  -e, --encode <ENCODE>  Encode input file path
  -o, --output <OUTPUT>  Output file path
```

It accepts only 16-bit mono WAV files. The ADPCM format is as follows.
| Bytes | Description |
| --- | --- |
| 4 | "ADPC" |
| 4 | Simple Rate |
| 4 | Length of data |
| N | Data |
