use crate::alpha::*;
use std::ops::{Add, AddAssign, Mul, Div, Rem};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenPoly(pub Vec<Alpha>);

impl GenPoly {
    pub fn normalize(&mut self) {
        let trailing_zeros = self.0.iter().rev().take_while(|alpha| alpha.0 == 0).count();
        self.0.truncate(self.0.len() - trailing_zeros);
    }

    pub fn normalized(mut self) -> Self {
        self.normalize();
        self
    }

    pub fn degree(&self) -> usize {
        self.0.len().saturating_sub(1)
    }

    pub fn div_rem(self, rhs: Self) -> (Self, Self) {
        let mut quotient = GenPoly(vec![Alpha(0); self.degree() - rhs.degree() + 1]);
        let mut remainder = self.clone();

        while remainder.degree() >= rhs.degree() {
            let q_deg: usize = remainder.degree() - rhs.degree();
            let q_coeff = remainder.0[remainder.degree()] / rhs.0[rhs.degree()];
            quotient.0[q_deg] = q_coeff;

            let subtractor = {
                let mut polynomial = vec![Alpha(0); remainder.0.len()];
                for (i, &rhs_coeff) in rhs.0.iter().enumerate() {
                    polynomial[q_deg + i] = q_coeff * rhs_coeff;
                }
                GenPoly(polynomial)
            };

            remainder += subtractor;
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
}

impl Add for GenPoly {
    type Output = GenPoly;

    fn add(mut self, mut rhs: Self) -> Self::Output {
        let new_len = self.0.len().max(rhs.0.len());
        self.0.resize(new_len, Alpha(0));
        rhs.0.resize(new_len, Alpha(0));
        for (lhs, rhs) in self.0.iter_mut().zip(rhs.0.into_iter())  {
            *lhs = *lhs + rhs;
        }
        self.normalized()
    }
}

impl AddAssign for GenPoly {
    fn add_assign(&mut self, rhs: Self) {
        *self = self.clone() + rhs;
    }
}

impl Mul for GenPoly {
    type Output = GenPoly;

    fn mul(self, rhs: Self) -> Self::Output {
        let mut product = GenPoly(vec![Alpha(0); self.degree() + rhs.degree() + 1]);
        for (lhs_deg, lhs_alpha) in self.0.iter().enumerate() {
            for (rhs_deg, rhs_alpha) in rhs.0.iter().enumerate() {
                product.0[lhs_deg + rhs_deg] += *lhs_alpha * *rhs_alpha;
            }
        }
        product.normalized()
    }
}

impl Div for GenPoly {
    type Output = GenPoly;

    fn div(self, rhs: Self) -> Self::Output {
        let (quotient, _) = self.div_rem(rhs);
        quotient
    }
}

impl Rem for GenPoly {
    type Output = GenPoly;

    fn rem(self, rhs: Self) -> Self::Output {
        let (_, remainder) = self.div_rem(rhs);
        remainder
    }
}
