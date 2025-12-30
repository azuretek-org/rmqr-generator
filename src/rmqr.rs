use crate::ec::*;
use crate::*;
use bitvec::prelude::*;

pub struct Rmqr {
    pub height: usize,
    pub width: usize,
    pub ec_level: EcLevel,
}

impl Rmqr {
    pub fn new(height: usize, width: usize, ec_level: EcLevel) -> Self {
        let _ = Rmqr::_index(height, width);
        Rmqr { height, width, ec_level }
    }

    pub const fn height(&self) -> usize {
        self.height
    }

    pub const fn width(&self) -> usize {
        self.width
    }

    pub const fn index(&self) -> usize {
        Rmqr::_index(self.height, self.width)
    }

    const fn _index(height: usize, width: usize) -> usize {
        match (height, width) {
            (7, 43) => 0,
            (7, 59) => 1,
            (7, 77) => 2,
            (7, 99) => 3,
            (7, 139) => 4,
            (9, 43) => 5,
            (9, 59) => 6,
            (9, 77) => 7,
            (9, 99) => 8,
            (9, 139) => 9,
            (11, 27) => 10,
            (11, 43) => 11,
            (11, 59) => 12,
            (11, 77) => 13,
            (11, 99) => 14,
            (11, 139) => 15,
            (13, 27) => 16,
            (13, 43) => 17,
            (13, 59) => 18,
            (13, 77) => 19,
            (13, 99) => 20,
            (13, 139) => 21,
            (15, 43) => 22,
            (15, 59) => 23,
            (15, 77) => 24,
            (15, 99) => 25,
            (15, 139) => 26,
            (17, 43) => 27,
            (17, 59) => 28,
            (17, 77) => 29,
            (17, 99) => 30,
            (17, 139) => 31,
            _ => panic!("Invalid rMQR version dimensions"),
        }
    }

    const fn alignment_pattern_positions(&self) -> &'static [usize] {
        match self.width {
            27 => &[],
            43 => &[21],
            59 => &[19, 39],
            77 => &[25, 51],
            99 => &[23, 49, 75],
            139 => &[27, 55, 83, 111],
            _ => unreachable!(),
        }
    }

    pub fn draw_frame(&self, canvas: &mut Canvas) {
        let w = self.width;
        let h = self.height;
        let version = self;

        // finder pattern
        for r in 0..7 {
            for c in 0..7 {
                let is_border = r == 0 || r == 6 || c == 0 || c == 6;
                let is_inner = (2 <= r && r <= 4) && (2 <= c && c <= 4);
                if is_border || is_inner {
                    canvas.set(r, c, true);
                }
            }
        }

        // finder sub pattern
        for r in 0..5 {
            for c in 0..5 {
                let is_border = r == 0 || r == 4 || c == 0 || c == 4;
                let is_inner = r == 2 && c == 2;
                if is_border || is_inner {
                    canvas.set(h - 1 - r, w - 1 - c, true);
                }
            }
        }

        // top
        for c in (8..w).filter(|c| c % 2 == 0 || *c == w - 2) {
            canvas.set(0, c, true);
        }

        // bottom
        for c in (0..w - 5).filter(|c| c % 2 == 0 || *c == 1) {
            canvas.set(h - 1, c, true);
        }

        // left
        for r in (8..h).filter(|r| r % 2 == 0 || *r == h - 2) {
            canvas.set(r, 0, true);
        }

        // right
        for r in (0..h - 5).filter(|r| r % 2 == 0 || *r == 1) {
            canvas.set(r, w - 1, true);
        }

        // alignment patterns
        let alignment_pattern_positions = version.alignment_pattern_positions();
        for c in alignment_pattern_positions.iter() {
            for r in (0..h).filter(|r| r % 2 == 0) {
                canvas.set(r, *c, true);
            }

            canvas.set(1, *c - 1, true);
            canvas.set(1, *c + 1, true);
            canvas.set(2, *c - 1, true);
            canvas.set(2, *c + 1, true);
            canvas.set(h - 2, *c - 1, true);
            canvas.set(h - 2, *c + 1, true);
            canvas.set(h - 3, *c - 1, true);
            canvas.set(h - 3, *c + 1, true);
        }
    }

    pub fn draw_format_information(&self, canvas: &mut Canvas) {
        let gen_poly = RsPolynomial(vec![
            ALPHA_EXP[0],
            Alpha(0),
            ALPHA_EXP[0],
            Alpha(0),
            Alpha(0),
            ALPHA_EXP[0],
            Alpha(0),
            Alpha(0),
            ALPHA_EXP[0],
            ALPHA_EXP[0],
            ALPHA_EXP[0],
            ALPHA_EXP[0],
            ALPHA_EXP[0],
        ]);
        let mask_main = 0b011111101010110010;
        let mask_sub = 0b100000101001111011;

        let raw = (self.ec_level.0 << 5 | self.index()) << 12;
        let rem = (RsPolynomial::from_usize(raw) % gen_poly).to_usize();
        let raw = raw | rem;

        let main = raw ^ mask_main;
        let sub = raw ^ mask_sub;
        // dbg!(main, sub);

        for (i, b) in (0..18).map(|i| (i, (main >> i) & 1)) {
            canvas.set((i % 5) + 1, (i / 5) + 8, b == 1);
        }
        for (i, b) in (0..18).map(|i| (i, (sub >> i) & 1)) {
            if i >= 15 {
                canvas.set(self.height - 6, self.width - 5 + (i - 15), b == 1);
            } else {
                canvas.set(self.height - 6 + (i % 5), self.width - 8 + (i / 5), b == 1);
            }
        }
    }

    fn is_function_pattern(&self, row: usize, col: usize) -> bool {
        let w = self.width;
        let h = self.height;

        // alignment patterns
        for ac in self.alignment_pattern_positions().iter() {
            if col == *ac {
                return true;
            }
            if col == ac - 1 || col == ac + 1 {
                if row <= 2 || row >= h - 3 {
                    return true;
                }
            }
        }

        // timing patterns
        if row == 0 || row == h - 1 || col == 0 || col == w - 1 {
            return true;
        }

        // corner finder patterns
        if (row == 1 && col == w - 2) || (row == h - 2 && col == 1) {
            return true;
        }

        // finder pattern and finder sub pattern
        if (row <= 7 && col <= 7) || (row >= h - 5) && (col >= w - 5) {
            return true;
        }

        // format informations (finder pattern side)
        if (row <= 5 && col <= 10) || (row <= 3 && col == 11) {
            return true;
        }
        // format informations (finder sub pattern side)
        if row >= h - 6 && (w - 8 <= col && col <= w - 3) {
            return true;
        }

        false
    }

    fn is_mask(row: usize, col: usize) -> bool {
        ((row / 2) + (col / 3)) % 2 == 0
    }

    pub fn draw_encoding_region(&self, canvas: &mut Canvas, encoded_data: &BitVec<u8, Msb0>) {
        let blocks = EcBlock::blocks_from_data(self, encoded_data);
        let final_message = EcBlock::final_message_codewords(&blocks);

        let mut col = self.width - 2;
        let mut row = self.height - 6;
        let mut upward = true;
        let mut i = 0;

        while col > 0 {
            if row == (if upward { 0 } else { self.height - 1 }) {
                col = col.saturating_sub(2);
                upward = !upward;
                continue;
            }

            for offset in 0..=1 {
                let c = col - offset;
                if self.is_function_pattern(row, c) {
                    continue;
                }

                let bit = final_message.get(i).map(|b| *b).unwrap_or(false) ^ Rmqr::is_mask(row, c);
                i += 1;

                canvas.set(row, c, bit);
            }

            if upward {
                row -= 1;
            } else {
                row += 1;
            }
        }
    }
}
