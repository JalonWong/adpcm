use adpcm;
use clap::Parser;
use hound;
use std::{
    fs::{self, File},
    io::Write,
    path::PathBuf,
};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Decode input file path
    #[arg(short, long)]
    decode: Option<PathBuf>,

    /// Encode input file path
    #[arg(short, long)]
    encode: Option<PathBuf>,

    /// Output file path
    #[arg(short, long)]
    output: PathBuf,
}

fn main() {
    let args = Args::parse();

    if let Some(input) = args.decode {
        decode_file(input, args.output);
    } else if let Some(input) = args.encode {
        encode_file(input, args.output);
    } else {
        eprintln!("Please specify either --decode or --encode option.");
    }
}

fn decode_file(input: PathBuf, output: PathBuf) {
    let (sample_rate, data) = read_adpcm_file(&input);
    let mut decoder = adpcm::Decoder::new();
    let rst = decoder.decode_to_vec(&data);

    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(output, spec).unwrap();
    for sample in rst {
        writer.write_sample(sample).unwrap();
    }
    writer.finalize().unwrap();
}

fn encode_file(input: PathBuf, output: PathBuf) {
    let mut reader = hound::WavReader::open(input).unwrap();
    let spec = reader.spec();
    assert_eq!(spec.channels, 1, "Only mono WAV files are supported.");
    assert_eq!(
        spec.bits_per_sample, 16,
        "Only 16-bit WAV files are supported."
    );
    let samples: Vec<i16> = reader.samples::<i16>().map(|s| s.unwrap()).collect();

    let mut encoder = adpcm::Encoder::new();
    let rst = encoder.encode_to_vec(&samples);

    write_adpcm_file(&output, spec.sample_rate, &rst);
}

fn read_adpcm_file(path: &PathBuf) -> (u32, Vec<u8>) {
    let bytes = fs::read(path).unwrap();
    assert_eq!(&bytes[0..4], b"ADPC", "Invalid ADPCM file format.");
    assert_eq!(
        bytes.len(),
        12 + u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize,
        "Invalid ADPCM file length."
    );
    let sample_rate = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    (sample_rate, bytes[12..].to_vec())
}

fn write_adpcm_file(path: &PathBuf, sample_rate: u32, data: &[u8]) {
    let mut out = File::create(path).unwrap();
    out.write_all(b"ADPC").unwrap();
    out.write_all(sample_rate.to_le_bytes().as_ref()).unwrap();
    out.write_all((data.len() as u32).to_le_bytes().as_ref())
        .unwrap();
    out.write_all(data).unwrap();
}
