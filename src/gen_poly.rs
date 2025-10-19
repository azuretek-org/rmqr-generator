use crate::alpha::Alpha;
use std::ops::Add;

#[derive(Debug, PartialEq, Eq)]
pub struct GenPoly(pub Vec<Alpha>);

impl GenPoly {
    pub fn normalize(&mut self) { // TODO: leading zeros じゃなくていいのか？
        let trailing_zeros = self.0.iter().rev().take_while(|alpha| alpha.0 == 0).count();
        self.0.truncate(self.0.len() - trailing_zeros);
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
