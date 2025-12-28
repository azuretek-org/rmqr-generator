use std::sync::LazyLock;
use std::{
    fmt::{self, Debug, Display},
    ops::{Add, AddAssign, Div, Mul, MulAssign},
};

#[derive(Copy, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
pub struct Alpha(pub u8);

impl Display for Alpha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 == 0 {
            write!(f, "0")
        } else {
            // write!(f, "α^{}", ALPHA_LOG[self.0 as usize])
            write!(f, "{:08b}", self.0)
        }
    }
}

impl Debug for Alpha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Display::fmt(self, f) // Display と同じ
    }
}

pub static ALPHA_EXP: LazyLock<[Alpha; 255]> = LazyLock::new(|| Alpha::generate_alpha_exp_table());

pub static ALPHA_LOG: LazyLock<[u8; 256]> = LazyLock::new(|| Alpha::generate_alpha_log_table());

impl Alpha {
    const PRIMITIVE_POLYNOMIAL: Alpha = Alpha(0b0001_1101);

    pub fn mul_alpha(&self) -> Alpha {
        // MSB is 1; if shifted left, it will overflow
        if self.0 >= 0x80 {
            Alpha(self.0 << 1) + Alpha::PRIMITIVE_POLYNOMIAL
        } else {
            Alpha(self.0 << 1)
        }
    }

    pub fn generate_alpha_exp_table() -> [Alpha; 255] {
        let mut exp_table = [Alpha(0); 255]; // 2^8
        exp_table[0] = Alpha(1);
        for i in 1..u8::MAX as usize {
            exp_table[i] = exp_table[i - 1].mul_alpha();
        }
        exp_table
    }

    pub fn generate_alpha_log_table() -> [u8; 256] {
        let mut log_table = [0; 256];
        for (exp, alpha) in ALPHA_EXP.iter().enumerate() {
            log_table[alpha.0 as usize] = exp as u8;
        }
        log_table
    }

    pub fn pow(self, exponent: usize) -> Alpha {
        if self.0 == 0 {
            return Alpha(0);
        }
        let base_exp = ALPHA_LOG[self.0 as usize] as usize;
        let pow_exp = (base_exp * exponent) % 255;
        ALPHA_EXP[pow_exp]
    }
}

impl Add for Alpha {
    type Output = Alpha;

    fn add(self, rhs: Self) -> Self::Output {
        Alpha(self.0 ^ rhs.0)
    }
}

impl AddAssign for Alpha {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Mul for Alpha {
    type Output = Alpha;

    fn mul(self, rhs: Self) -> Self::Output {
        if (self.0 == 0) || (rhs.0 == 0) {
            return Alpha(0);
        }
        let self_exp = ALPHA_LOG[self.0 as usize];
        let rhs_exp = ALPHA_LOG[rhs.0 as usize];
        let mul_exp = (self_exp as usize + rhs_exp as usize) % 255; // exponent laws
        ALPHA_EXP[mul_exp]
    }
}

impl MulAssign for Alpha {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Div for Alpha {
    type Output = Alpha;

    fn div(self, rhs: Self) -> Self::Output {
        if rhs.0 == 0 {
            panic!("Division by zero in GF(2^8)");
        }
        if self.0 == 0 {
            return Alpha(0);
        }
        let self_exp = ALPHA_LOG[self.0 as usize] as isize;
        let rhs_exp = ALPHA_LOG[rhs.0 as usize] as isize;
        let div_exp = (self_exp - rhs_exp).rem_euclid(255) as usize; // exponent laws
        ALPHA_EXP[div_exp]
    }
}
