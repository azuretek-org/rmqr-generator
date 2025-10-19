use crate::alpha::*;
use std::ops::{Add, AddAssign, Mul, Rem};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenPoly(pub Vec<Alpha>);

impl GenPoly {
    pub fn normalize(&mut self) {
        let trailing_zeros = self.0.iter().rev().take_while(|alpha| alpha.0 == 0).count();
        self.0.truncate(self.0.len() - trailing_zeros);
    }

    pub fn degree(&self) -> usize {
        self.0.len().saturating_sub(1)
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
        self.normalize();
        self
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
        product.normalize();
        product
    }
}

impl Rem for GenPoly {
    type Output = GenPoly;

    fn rem(self, rhs: Self) -> Self::Output {
        let mut quotient = GenPoly(vec![Alpha(0); self.degree() - rhs.degree() + 1]);
        let mut remainder = self.clone();
        while remainder.degree() >= rhs.degree() {

        }
        let alpha = self.0[self.degree()] / rhs.0[rhs.degree()];
        let len = quotient.0.len();
        quotient.0[len - 1] = alpha;
        
        quotient.normalize();
        quotient
    }
}
