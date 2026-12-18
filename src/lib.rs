#![doc = include_str!("../README.md")]
#![cfg_attr(not(feature = "std"), no_std)]

#[derive(Default)]
pub struct Encoder {
    prev_value: i16,
    index: i8,
    tmp_data: u8,
    tmp_flag: u8,
}

impl Encoder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Resets the encoder state to its initial values.
    pub fn reset(&mut self) {
        self.prev_value = 0;
        self.index = 0;
        self.tmp_flag = 0;
    }

    /// Encodes a slice of 16-bit PCM samples into ADPCM format.
    /// `output.len >= (input.len() + 1) / 2` is required.
    pub fn encode(&mut self, input: &[i16], output: &mut [u8]) -> usize {
        let mut prev_value = self.prev_value as i32;
        let mut i = 0;

        for val in input {
            // get the step value
            let mut step = STEP_SIZE_TABLE[self.index as usize] as i32;

            // compute difference with previous value
            let mut diff = *val as i32 - prev_value;
            let mut code = if diff < 0 {
                diff = -diff;
                8
            } else {
                0
            };

            // divide and clamp
            /* Note:
             * This code *approximately* computes:
             *    code = diff * 4 / step;
             *    vp_diff = (code + 0.5) * step / 4;
             * but in shift step bits are dropped. The net result of this is
             * that even if you have fast mul/div hardware you cannot put it to
             * good use since the fixup would be too expensive.
             */
            let mut vp_diff = step >> 3;
            if diff >= step {
                code |= 4;
                diff -= step;
                vp_diff += step;
            }
            step >>= 1;
            if diff >= step {
                code |= 2;
                diff -= step;
                vp_diff += step;
            }
            step >>= 1;
            if diff >= step {
                code |= 1;
                vp_diff += step;
            }

            // update previous value
            if code & 0x08 != 0 {
                prev_value -= vp_diff;
            } else {
                prev_value += vp_diff;
            }

            // clamp previous value to 16 bits
            prev_value = prev_value.clamp(i16::MIN as i32, i16::MAX as i32);

            // output value
            if self.tmp_flag != 0 {
                output[i] = (code & 0x0f) | self.tmp_data;
                i += 1;
            } else {
                self.tmp_data = (code << 4) & 0xf0;
            }
            self.tmp_flag = !self.tmp_flag;

            // update index values
            self.index += INDEX_TABLE[code as usize];
            self.index = self.index.clamp(0, 88);
        }

        self.prev_value = prev_value as i16;
        i
    }

    #[cfg(feature = "std")]
    pub fn encode_to_vec(&mut self, input: &[i16]) -> Vec<u8> {
        let mut output = vec![0; input.len().div_ceil(2)];
        let len = self.encode(input, &mut output);
        output.truncate(len);
        output
    }
}

#[derive(Default)]
pub struct Decoder {
    prev_value: i16,
    index: i8,
}

impl Decoder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Resets the decoder state to its initial values.
    pub fn reset(&mut self) {
        self.prev_value = 0;
        self.index = 0;
    }

    /// Decodes a slice of ADPCM data into 16-bit PCM samples.
    /// `output.len >= input.len() * 2` is required.
    pub fn decode(&mut self, input: &[u8], output: &mut [i16]) -> usize {
        let mut prev_value = self.prev_value as i32;
        let mut i = 0;

        for val in input {
            for j in 0..2 {
                // get the step value
                let step = STEP_SIZE_TABLE[self.index as usize] as i32;

                // get the code value
                let code = if j == 0 { val >> 4 } else { val & 0x0f };

                // compute difference and new predicted value
                // diff = (code + 0.5) * step / 4
                let mut diff = step >> 3;
                if code & 4 != 0 {
                    diff += step;
                }
                if code & 2 != 0 {
                    diff += step >> 1;
                }
                if code & 1 != 0 {
                    diff += step >> 2;
                }

                if code & 8 != 0 {
                    prev_value -= diff;
                } else {
                    prev_value += diff;
                }

                // clamp output value
                prev_value = prev_value.clamp(i16::MIN as i32, i16::MAX as i32);

                // output value
                output[i] = prev_value as i16;
                i += 1;

                // update index value
                self.index += INDEX_TABLE[code as usize];
                self.index = self.index.clamp(0, 88);
            }
        }

        self.prev_value = prev_value as i16;
        i
    }

    #[cfg(feature = "std")]
    pub fn decode_to_vec(&mut self, input: &[u8]) -> Vec<i16> {
        let mut output = vec![0; input.len() * 2];
        let len = self.decode(input, &mut output);
        output.truncate(len);
        output
    }
}

const STEP_SIZE_TABLE: [i16; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];

const INDEX_TABLE: [i8; 16] = [-1, -1, -1, -1, 2, 4, 6, 8, -1, -1, -1, -1, 2, 4, 6, 8];
