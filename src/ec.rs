use crate::rs_polynomial::*;
use crate::Rmqr;
use bitvec::prelude::*;
use std::cmp::min;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EcLevel(pub usize);

impl EcLevel {
    pub const M: EcLevel = EcLevel(0); // 15%
    pub const H: EcLevel = EcLevel(1); // 30%
}

#[derive(Debug, Clone, Copy)]
pub struct EcBlockCharacteristics {
    n_blocks: usize, // Number of error correction blocks
    n: usize,        // Total number of codewords per block
    k: usize,        // Number of data codewords per block
    t: usize,        // Error correction capacity per block
}

impl EcBlockCharacteristics {
    const fn new(n_blocks: usize, n: usize, k: usize, t: usize) -> Self {
        EcBlockCharacteristics { n_blocks, n, k, t }
    }

    pub const fn n_blocks(&self) -> usize {
        self.n_blocks
    }

    pub const fn n(&self) -> usize {
        self.n
    }

    pub const fn k(&self) -> usize {
        self.k
    }

    pub const fn t(&self) -> usize {
        self.t
    }

    pub const fn characteristics(version: &Rmqr) -> &'static [Self] {
        match (version.index(), version.ec_level) {
            (0, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 13, 6, 3)] },                                                // R7x43-M
            (0, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 13, 3, 5)] },                                                // R7x43-H
            (1, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 21, 12, 4)] },                                               // R7x59-M
            (1, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 21, 7, 7)] },                                                // R7x59-H
            (2, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 32, 20, 6)] },                                               // R7x77-M
            (2, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 32, 10, 11)] },                                              // R7x77-H
            (3, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 44, 28, 8)] },                                               // R7x99-M
            (3, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 44, 14, 15)] },                                              // R7x99-H
            (4, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 68, 44, 12)] },                                              // R7x139-M
            (4, EcLevel::H) => const { &[EcBlockCharacteristics::new(2, 34, 12, 11)] },                                              // R7x139-H
            (5, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 21, 12, 4)] },                                               // R9x43-M
            (5, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 21, 7, 7)] },                                                // R9x43-H
            (6, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 33, 21, 6)] },                                               // R9x59-M
            (6, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 33, 11, 11)] },                                              // R9x59-H
            (7, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 49, 31, 9)] },                                               // R9x77-M
            (7, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 24, 8, 8), EcBlockCharacteristics::new(1, 25, 9, 8)] },      // R9x77-H
            (8, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 66, 42, 12)] },                                              // R9x99-M
            (8, EcLevel::H) => const { &[EcBlockCharacteristics::new(2, 33, 11, 11)] },                                              // R9x99-H
            (9, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 49, 31, 9), EcBlockCharacteristics::new(1, 50, 32, 9)] },    // R9x139-M
            (9, EcLevel::H) => const { &[EcBlockCharacteristics::new(3, 33, 11, 11)] },                                              // R9x139-H
            (10, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 15, 7, 3)] },                                               // R11x27-M
            (10, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 15, 5, 5)] },                                               // R11x27-H
            (11, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 31, 19, 6)] },                                              // R11x43-M
            (11, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 31, 11, 10)] },                                             // R11x43-H
            (12, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 47, 31, 8)] },                                              // R11x59-M
            (12, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 23, 7, 8), EcBlockCharacteristics::new(1, 24, 8, 8)] },     // R11x59-H
            (13, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 67, 43, 12)] },                                             // R11x77-M
            (13, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 33, 11, 11), EcBlockCharacteristics::new(1, 34, 12, 11)] }, // R11x77-H
            (14, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 44, 28, 8), EcBlockCharacteristics::new(1, 45, 29, 8)] },   // R11x99-M
            (14, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 44, 14, 15), EcBlockCharacteristics::new(1, 45, 15, 15)] }, // R11x99-H
            (15, EcLevel::M) => const { &[EcBlockCharacteristics::new(2, 66, 42, 12)] },                                             // R11x139-M
            (15, EcLevel::H) => const { &[EcBlockCharacteristics::new(3, 44, 14, 15)] },                                             // R11x139-H
            (16, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 21, 12, 4)] },                                              // R13x27-M
            (16, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 21, 7, 7)] },                                               // R13x27-H
            (17, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 41, 27, 7)] },                                              // R13x43-M
            (17, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 41, 13, 14)] },                                             // R13x43-H
            (18, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 60, 38, 11)] },                                             // R13x59-M
            (18, EcLevel::H) => const { &[EcBlockCharacteristics::new(2, 30, 10, 10)] },                                             // R13x59-H
            (19, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 42, 26, 8), EcBlockCharacteristics::new(1, 43, 27, 8)] },   // R13x77-M
            (19, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 42, 14, 14), EcBlockCharacteristics::new(1, 43, 15, 14)] }, // R13x77-H
            (20, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 56, 36, 10), EcBlockCharacteristics::new(1, 57, 37, 10)] }, // R13x99-M
            (20, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 37, 11, 13), EcBlockCharacteristics::new(2, 38, 12, 13)] }, // R13x99-H
            (21, EcLevel::M) => const { &[EcBlockCharacteristics::new(2, 55, 35, 10), EcBlockCharacteristics::new(1, 56, 36, 10)] }, // R13x139-M
            (21, EcLevel::H) => const { &[EcBlockCharacteristics::new(2, 41, 13, 14), EcBlockCharacteristics::new(2, 42, 14, 14)] }, // R13x139-H
            (22, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 51, 33, 9)] },                                              // R15x43-M
            (22, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 25, 7, 9), EcBlockCharacteristics::new(1, 26, 8, 9)] },     // R15x43-H
            (23, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 74, 48, 13)] },                                             // R15x59-M
            (23, EcLevel::H) => const { &[EcBlockCharacteristics::new(2, 37, 13, 12)] },                                             // R15x59-H
            (24, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 51, 33, 9), EcBlockCharacteristics::new(1, 52, 34, 9)] },   // R15x77-M
            (24, EcLevel::H) => const { &[EcBlockCharacteristics::new(2, 34, 10, 12), EcBlockCharacteristics::new(1, 35, 11, 12)] }, // R15x77-H
            (25, EcLevel::M) => const { &[EcBlockCharacteristics::new(2, 68, 44, 12)] },                                             // R15x99-M
            (25, EcLevel::H) => const { &[EcBlockCharacteristics::new(4, 34, 12, 11)] },                                             // R15x99-H
            (26, EcLevel::M) => const { &[EcBlockCharacteristics::new(2, 66, 42, 12), EcBlockCharacteristics::new(1, 67, 43, 12)] }, // R15x139-M
            (26, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 39, 13, 13), EcBlockCharacteristics::new(4, 40, 14, 13)] }, // R15x139-H
            (27, EcLevel::M) => const { &[EcBlockCharacteristics::new(1, 61, 39, 11)] },                                             // R17x43-M
            (27, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 30, 10, 10), EcBlockCharacteristics::new(1, 31, 11, 10)] }, // R17x43-H
            (28, EcLevel::M) => const { &[EcBlockCharacteristics::new(2, 44, 28, 8)] },                                              // R17x59-M
            (28, EcLevel::H) => const { &[EcBlockCharacteristics::new(2, 44, 14, 15)] },                                             // R17x59-H
            (29, EcLevel::M) => const { &[EcBlockCharacteristics::new(2, 61, 39, 11)] },                                             // R17x77-M
            (29, EcLevel::H) => const { &[EcBlockCharacteristics::new(1, 40, 12, 14), EcBlockCharacteristics::new(2, 41, 13, 14)] }, // R17x77-H
            (30, EcLevel::M) => const { &[EcBlockCharacteristics::new(2, 53, 33, 10), EcBlockCharacteristics::new(1, 54, 34, 10)] }, // R17x99-M
            (30, EcLevel::H) => const { &[EcBlockCharacteristics::new(4, 40, 14, 13)] },                                             // R17x99-H
            (31, EcLevel::M) => const { &[EcBlockCharacteristics::new(4, 58, 38, 10)] },                                             // R17x139-M
            (31, EcLevel::H) => const { &[EcBlockCharacteristics::new(2, 38, 12, 13), EcBlockCharacteristics::new(4, 39, 13, 13)] }, // R17x139-H
            _ => panic!("Invalid rMQR version index"),
        }
    }

    pub fn validate_data_capacity(version: &Rmqr, n_data_codewords: usize) {
        let characteristics = EcBlockCharacteristics::characteristics(version);
        let total_k: usize = characteristics.iter().map(|block| block.n_blocks() * block.k()).sum();

        if n_data_codewords > total_k {
            panic!("Exceeded data capacity: {} > {}", n_data_codewords, total_k);
        }
    }
}

#[derive(Debug, Clone)]
pub struct EcBlock {
    data: BitVec<u8, Msb0>,
    ec: BitVec<u8, Msb0>,
}

impl EcBlock {
    pub fn new(data: &BitVec<u8, Msb0>, n_ec_codewords: usize) -> Self {
        let data_polynomial = RsPolynomial::from_bitvec(&data);
        let generator_polynomial = RsPolynomial::generator_polynomial(n_ec_codewords);
        let ec_polynomial = (data_polynomial << n_ec_codewords) % generator_polynomial;
        let mut ec = ec_polynomial.to_bitvec();
        ec.resize(n_ec_codewords * 8, false); // padding

        EcBlock { data: data.clone(), ec }
    }

    pub fn blocks_from_data(version: &Rmqr, data: &BitVec<u8, Msb0>) -> Vec<EcBlock> {
        let characteristics = EcBlockCharacteristics::characteristics(version);
        let mut data = data.clone();
        let mut blocks = Vec::new();

        for block in characteristics.iter() {
            let h = block.n() - block.k();
            for _i in 0..block.n_blocks() {
                let len = min(block.k() * 8, data.len());
                let mut block_data: BitVec<u8, Msb0> = data.drain(..len).collect(); // take k bytes
                block_data.resize(block.k() * 8, false); // padding

                let block = EcBlock::new(&block_data, h);
                blocks.push(block);
            }
        }
        blocks
    }

    pub fn final_message_codewords(blocks: &Vec<EcBlock>) -> BitVec<u8, Msb0> {
        let mut final_message_codewords = BitVec::<u8, Msb0>::new();

        let max_data_len = blocks.iter().map(|block| block.data.len()).max().unwrap();
        let max_ec_len = blocks.iter().map(|block| block.ec.len()).max().unwrap();

        // Data codewords
        for i in (0..max_data_len).step_by(8) {
            for block in blocks.iter() {
                if i < block.data.len() {
                    final_message_codewords.extend(block.data[i..i + 8].iter());
                }
            }
        }

        // Error correction codewords
        for i in (0..max_ec_len).step_by(8) {
            for block in blocks.iter() {
                if i < block.ec.len() {
                    final_message_codewords.extend(block.ec[i..i + 8].iter());
                }
            }
        }

        final_message_codewords
    }
}
