use adpcm;
use std::{fs, path::PathBuf, result};

#[test]
fn encode_segment() {
    let size = 1022;
    let bytes = random_bytes(size);
    let data: Vec<i16> = bytes
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]))
        .collect();

    let mut encoder = adpcm::Encoder::new();
    let out1 = encoder.encode_to_vec(&data);
    assert_eq!(out1.len(), size / 4);

    encoder.reset();
    let n = 100;
    let mut out2 = encoder.encode_to_vec(&data[0..n]);
    out2.extend(encoder.encode_to_vec(&data[n..]));
    assert_eq!(out1, out2);

    encoder.reset();
    let n = 201;
    let mut out2 = encoder.encode_to_vec(&data[0..n]);
    out2.extend(encoder.encode_to_vec(&data[n..]));
    assert_eq!(out1, out2);
}

#[test]
fn decode_segment() {
    let size = 4096;
    let data = random_bytes(size);

    let mut decoder = adpcm::Decoder::new();
    let out1 = decoder.decode_to_vec(&data);
    assert_eq!(out1.len(), size * 2);

    let n = rand::random_range(500..2000);

    decoder.reset();
    let mut out2 = decoder.decode_to_vec(&data[0..n]);
    out2.extend(decoder.decode_to_vec(&data[n..]));
    assert_eq!(out1, out2);
}

#[test]
fn encode_data() {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("tests/data");

    let src = read_wav_file(&path.join("hello.wav"));
    let result = read_adpcm_file(&path.join("encoded.data"));

    let mut encoder = adpcm::Encoder::new();
    let buff = encoder.encode_to_vec(&src);
    assert_eq!(buff, result);
}

#[test]
fn decode_data() {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("tests/data");

    let src = read_adpcm_file(&path.join("encoded.data"));
    let result = read_wav_file(&path.join("decoded.wav"));

    let mut decoder = adpcm::Decoder::new();
    let buff = decoder.decode_to_vec(&src);
    assert_eq!(buff, result);
}

fn read_wav_file(path: &PathBuf) -> Vec<i16> {
    let bytes = fs::read(path).unwrap();
    bytes[44..]
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]))
        .collect()
}

fn read_adpcm_file(path: &PathBuf) -> Vec<u8> {
    let bytes = fs::read(path).unwrap();
    bytes[12..].to_vec()
}

fn random_bytes(size: usize) -> Vec<u8> {
    (0..size).map(|_| rand::random()).collect()
}
