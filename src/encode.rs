use crate::*;
use bitvec::prelude::*;

#[derive(Debug, Clone, Copy)]
pub enum Mode {
    Numeric,
    Alphanumeric,
    Byte,
    Kanji,
}

impl Mode {
    fn n_char_count_indicator_bits(&self, version: &Rmqr) -> usize {
        // (numeric, alphanumeric, byte, kanji)
        let bits = match version.index() {
            0 => (4, 3, 3, 2),  // R7x43
            1 => (5, 5, 4, 3),  // R7x59
            2 => (6, 5, 5, 4),  // R7x77
            3 => (7, 6, 5, 5),  // R7x99
            4 => (7, 6, 6, 5),  // R7x139
            5 => (5, 5, 4, 3),  // R9x43
            6 => (6, 5, 5, 4),  // R9x59
            7 => (7, 6, 5, 5),  // R9x77
            8 => (7, 6, 6, 5),  // R9x99
            9 => (8, 7, 6, 6),  // R9x139
            10 => (4, 4, 3, 2), // R11x27
            11 => (6, 5, 5, 4), // R11x43
            12 => (7, 6, 5, 5), // R11x59
            13 => (7, 6, 6, 5), // R11x77
            14 => (8, 7, 6, 6), // R11x99
            15 => (8, 7, 7, 6), // R11x139
            16 => (5, 5, 4, 3), // R13x27
            17 => (6, 6, 5, 5), // R13x43
            18 => (7, 6, 6, 5), // R13x59
            19 => (7, 7, 6, 6), // R13x77
            20 => (8, 7, 7, 6), // R13x99
            21 => (8, 8, 7, 7), // R13x139
            22 => (7, 6, 6, 5), // R15x43
            23 => (7, 7, 6, 5), // R15x59
            24 => (8, 7, 7, 6), // R15x77
            25 => (8, 7, 7, 6), // R15x99
            26 => (9, 8, 7, 7), // R15x139
            27 => (7, 6, 6, 5), // R17x43
            28 => (8, 7, 6, 6), // R17x59
            29 => (8, 7, 7, 6), // R17x77
            30 => (8, 8, 7, 6), // R17x99
            31 => (9, 8, 8, 7), // R17x139
            _ => panic!("Invalid rMQR version index"),
        };

        match self {
            Mode::Numeric => bits.0,
            Mode::Alphanumeric => bits.1,
            Mode::Byte => bits.2,
            Mode::Kanji => bits.3,
        }
    }

    fn mode_indicator(&self) -> BitVec<u8, Msb0> {
        match self {
            Mode::Numeric => bitvec![u8, Msb0; 0, 0, 1],      // 001
            Mode::Alphanumeric => bitvec![u8, Msb0; 0, 1, 0], // 010
            Mode::Byte => bitvec![u8, Msb0; 0, 1, 1],         // 011
            Mode::Kanji => bitvec![u8, Msb0; 1, 0, 0],        // 100
        }
    }

    fn char_count_indicator(&self, version: &Rmqr, char_count: usize) -> BitVec<u8, Msb0> {
        let n_bits = self.n_char_count_indicator_bits(version);
        let max_char_count = (1 << n_bits) - 1;

        if char_count > max_char_count {
            panic!("Character count {} exceeds maximum {} ({} bits)", char_count, max_char_count, n_bits);
        }

        bitvec_from_usize(char_count, n_bits)
    }
}

fn bitvec_from_usize(value: usize, n_bits: usize) -> BitVec<u8, Msb0> {
    let all_bits = value.to_be_bytes().view_bits::<Msb0>().to_bitvec();
    all_bits[(all_bits.len() - n_bits)..].to_bitvec()
}

pub fn encode_byte_segment(version: &Rmqr, bytes: &[u8]) -> BitVec<u8, Msb0> {
    EcBlockCharacteristics::validate_data_capacity(version, bytes.len());

    let mode_indicator = Mode::Byte.mode_indicator().to_bitvec();
    let char_count_indicator = Mode::Byte.char_count_indicator(version, bytes.len());
    let payload = BitSlice::<u8, Msb0>::from_slice(bytes);

    let mut segment = mode_indicator;
    segment.extend_from_bitslice(&char_count_indicator);
    segment.extend_from_bitslice(payload);

    segment
}
