use crate::alpha::*;
use bitvec::prelude::*;
use std::{
    fmt::{self, Display},
    ops::{Add, AddAssign, Div, Mul, MulAssign, Rem, Shl, ShlAssign},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RsPolynomial(pub Vec<Alpha>);

impl Display for RsPolynomial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let bytes = self.0.iter().map(|alpha| ALPHA_LOG[alpha.0 as usize]).collect::<Vec<u8>>();
        write!(f, "{}", bytes.escape_ascii())
    }
}

impl RsPolynomial {
    pub fn normalize(&mut self) {
        let trailing_zeros = self.0.iter().rev().take_while(|alpha| alpha.0 == 0).count();
        self.0.truncate(self.len() - trailing_zeros);
    }

    pub fn normalized(&self) -> Self {
        let mut normalized = self.clone();
        normalized.normalize();
        normalized
    }

    pub fn degree(&self) -> usize {
        self.len().saturating_sub(1)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn div_rem(&self, rhs: &Self) -> (Self, Self) {
        // ゼロ多項式（空のベクトル）で割ることはできない
        if rhs.0.is_empty() {
            panic!("Division by zero polynomial");
        }

        // let mut quotient = Polynomial(vec![Alpha(0); self.degree() - rhs.degree() + 1]);
        let mut quotient = RsPolynomial(vec![Alpha(0); self.degree().saturating_sub(rhs.degree()) + 1]);
        let mut remainder = self.clone();

        // while remainder.degree() >= rhs.degree() {
        while !remainder.0.is_empty() && remainder.degree() >= rhs.degree() {
            let q_deg = remainder.degree() - rhs.degree();
            let q_coeff = remainder.0[remainder.degree()] / rhs.0[rhs.degree()];
            quotient.0[q_deg] = q_coeff;

            let subtractor = {
                let mut polynomial = vec![Alpha(0); remainder.len()];
                for (i, &rhs_coeff) in rhs.0.iter().enumerate() {
                    polynomial[q_deg + i] = q_coeff * rhs_coeff;
                }
                RsPolynomial(polynomial)
            };

            remainder += &subtractor;
            remainder.normalize();
        }
        quotient.normalize();

        (quotient, remainder)
    }

    pub fn assign_alpha(&self, alpha: Alpha) -> Alpha {
        let mut result = Alpha(0);
        for (i, coeff) in self.0.iter().enumerate() {
            result += alpha.pow(i) * *coeff;
        }
        result
    }

    pub fn generator_polynomial(degree: usize) -> Self {
        let mut gen_poly = RsPolynomial(vec![ALPHA_EXP[0]]); // start with polynomial "1"
        for i in 0..degree {
            let term = RsPolynomial(vec![ALPHA_EXP[i], ALPHA_EXP[0]]); // (x - α^i)
            gen_poly *= &term;
        }
        gen_poly.normalized()
    }

    // TODO: BchPolynomial を作るべき
    pub fn from_usize(n: usize) -> Self {
        let coefficients = (0..usize::BITS).map(|i| (n >> i) & 1).map(|a| Alpha(a as u8)).collect();
        RsPolynomial(coefficients).normalized()
    }

    // TODO: BchPolynomial を作るべき
    pub fn to_usize(&self) -> usize {
        self.0.iter().enumerate().fold(0, |acc, (i, &a)| acc | ((a.0 as usize) << i))
    }

    pub fn from_bytes(bytes: &[u8]) -> Self {
        let coefficients = bytes.iter().map(|&b| Alpha(b)).collect();
        RsPolynomial(coefficients).normalized()
    }

    pub fn from_bitvec(bitvec: &BitVec<u8, Msb0>) -> Self {
        let bytes = bitvec.as_raw_slice().iter().rev().cloned().collect::<Vec<u8>>();
        let coefficients = bytes.iter().map(|&b| Alpha(b)).collect();
        RsPolynomial(coefficients).normalized()
    }

    pub fn to_bitvec(&self) -> BitVec<u8, Msb0> {
        let bytes: Vec<u8> = self.0.iter().rev().map(|a| a.0).collect();
        BitVec::from_slice(&bytes)
    }
}

impl<'a, 'b> Add<&'b RsPolynomial> for &'a RsPolynomial {
    type Output = RsPolynomial;

    fn add(self, rhs: &'b RsPolynomial) -> Self::Output {
        let new_len = self.len().max(rhs.len());
        let mut result = RsPolynomial(vec![Alpha(0); new_len]);
        for i in 0..new_len {
            let lhs_val = self.0.get(i).copied().unwrap_or(Alpha(0));
            let rhs_val = rhs.0.get(i).copied().unwrap_or(Alpha(0));
            result.0[i] = lhs_val + rhs_val;
        }
        result.normalized()
    }
}

impl Add for RsPolynomial {
    type Output = RsPolynomial;

    fn add(self, rhs: Self) -> Self::Output {
        &self + &rhs
    }
}

impl<'a> AddAssign<&'a RsPolynomial> for RsPolynomial {
    fn add_assign(&mut self, rhs: &'a RsPolynomial) {
        *self = &*self + rhs;
    }
}

impl<'a, 'b> Mul<&'b RsPolynomial> for &'a RsPolynomial {
    type Output = RsPolynomial;

    fn mul(self, rhs: &'b RsPolynomial) -> Self::Output {
        let mut product = RsPolynomial(vec![Alpha(0); self.degree() + rhs.degree() + 1]);
        for (lhs_deg, lhs_alpha) in self.0.iter().enumerate() {
            for (rhs_deg, rhs_alpha) in rhs.0.iter().enumerate() {
                product.0[lhs_deg + rhs_deg] += *lhs_alpha * *rhs_alpha;
            }
        }
        product.normalized()
    }
}

impl Mul for RsPolynomial {
    type Output = RsPolynomial;

    fn mul(self, rhs: Self) -> Self::Output {
        &self * &rhs
    }
}

impl<'a> MulAssign<&'a RsPolynomial> for RsPolynomial {
    fn mul_assign(&mut self, rhs: &'a RsPolynomial) {
        *self = &*self * rhs;
    }
}

impl<'a, 'b> Div<&'b RsPolynomial> for &'a RsPolynomial {
    type Output = RsPolynomial;

    fn div(self, rhs: &'b RsPolynomial) -> Self::Output {
        let (quotient, _) = self.div_rem(rhs);
        quotient
    }
}

impl Div for RsPolynomial {
    type Output = RsPolynomial;

    fn div(self, rhs: Self) -> Self::Output {
        &self / &rhs
    }
}

impl<'a, 'b> Rem<&'b RsPolynomial> for &'a RsPolynomial {
    type Output = RsPolynomial;

    fn rem(self, rhs: &'b RsPolynomial) -> Self::Output {
        let (_, remainder) = self.div_rem(rhs);
        remainder
    }
}

impl Rem for RsPolynomial {
    type Output = RsPolynomial;

    fn rem(self, rhs: Self) -> Self::Output {
        &self % &rhs
    }
}

impl<'a> Shl<usize> for &'a RsPolynomial {
    type Output = RsPolynomial;

    fn shl(self, rhs: usize) -> Self::Output {
        if rhs == 0 {
            return self.clone();
        }
        let mut shifted = RsPolynomial(vec![Alpha(0); self.len() + rhs]);
        for i in (0..self.len()).rev() {
            shifted.0[rhs + i] = self.0[i];
        }
        shifted
    }
}

impl Shl<usize> for RsPolynomial {
    type Output = RsPolynomial;

    fn shl(self, rhs: usize) -> Self::Output {
        &self << rhs
    }
}

impl ShlAssign<usize> for RsPolynomial {
    fn shl_assign(&mut self, rhs: usize) {
        *self = &*self << rhs;
    }
}
