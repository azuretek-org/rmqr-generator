use itertools::Itertools;
use super::*;

#[test]
fn test_alpha_exp_correctness() {
    let alpha_exp = Alpha::generate_alpha_exp_table();
    assert_eq!(alpha_exp[0], Alpha(0b0000_0001)); // 1
    assert_eq!(alpha_exp[1], Alpha(0b0000_0010)); // 2
    assert_eq!(alpha_exp[2], Alpha(0b0000_0100)); // 4
    assert_eq!(alpha_exp[3], Alpha(0b0000_1000)); // 8
    assert_eq!(alpha_exp[4], Alpha(0b0001_0000)); // 16
    assert_eq!(alpha_exp[5], Alpha(0b0010_0000)); // 32
    assert_eq!(alpha_exp[6], Alpha(0b0100_0000)); // 64
    assert_eq!(alpha_exp[7], Alpha(0b1000_0000)); // 128
    assert_eq!(alpha_exp[8], Alpha(0b0001_1101)); // 29
    // ...
    assert_eq!(alpha_exp[254], Alpha(0b1000_1110)); // 142
}

#[test]
fn test_alpha_exp_uniqueness() {
    let alpha_exp = Alpha::generate_alpha_exp_table();
    let count = alpha_exp.iter().unique().count();
    assert_eq!(count, 255);
}

#[test]
fn test_alpha_log_correctness() {
    for i in 0..ALPHA_EXP.len() {
        let exp = ALPHA_EXP[i].0 as usize;
        let log = ALPHA_LOG[exp] as usize;
        assert_eq!(log, i);
    }
}

#[test]
fn test_alpha_add() {
    assert_eq!(ALPHA_EXP[0] + Alpha(0), ALPHA_EXP[0]);
    assert_eq!(ALPHA_EXP[0] + ALPHA_EXP[0], Alpha(0));
    assert_eq!(ALPHA_EXP[0] + ALPHA_EXP[1], ALPHA_EXP[25]);
}

#[test]
fn test_alpha_mul() {
    assert_eq!(Alpha(0) * ALPHA_EXP[0], Alpha(0));
    assert_eq!(ALPHA_EXP[6] * ALPHA_EXP[8], ALPHA_EXP[14]);
    assert_eq!(ALPHA_EXP[200] * ALPHA_EXP[100], ALPHA_EXP[45]);
}

#[test]
fn test_alpha_div() {
    assert_eq!(Alpha(0) / ALPHA_EXP[0], Alpha(0));
    assert_eq!(ALPHA_EXP[100] / ALPHA_EXP[5], ALPHA_EXP[95]);
    assert_eq!(ALPHA_EXP[45] / ALPHA_EXP[100], ALPHA_EXP[200]);
    assert_eq!(ALPHA_EXP[27] / ALPHA_EXP[50], ALPHA_EXP[232]);
}

#[test]
#[should_panic (expected = "Division by zero in GF(2^8)")]
fn test_alpha_div_by_zero() {
    let _ = ALPHA_EXP[0] / Alpha(0);
}

#[test]
fn test_genpoly_add() {
    assert_eq!(
        GenPoly(vec![Alpha(0)]) + GenPoly(vec![Alpha(0)]),
        GenPoly(vec![])
    );
    assert_eq!(
        GenPoly(vec![ALPHA_EXP[0]]) + GenPoly(vec![Alpha(0)]),
        GenPoly(vec![ALPHA_EXP[0]])
    );
    assert_eq!(
        GenPoly(vec![ALPHA_EXP[2]]) + GenPoly(vec![ALPHA_EXP[1]]),
        GenPoly(vec![ALPHA_EXP[26]])
    );
    assert_eq!(
        GenPoly(vec![Alpha(0), ALPHA_EXP[1]]) + GenPoly(vec![ALPHA_EXP[2]]),
        GenPoly(vec![ALPHA_EXP[2], ALPHA_EXP[1]])
    );
}

#[test]
fn test_genpoly_normalize() {
    let mut poly = GenPoly(vec![Alpha(0), ALPHA_EXP[1], Alpha(0), Alpha(0)]);
    poly.normalize();
    assert_eq!(
        poly,
        GenPoly(vec![Alpha(0), ALPHA_EXP[1]])
    );
}

#[test]
fn test_genpoly_mul() {
    assert_eq!(
        GenPoly(vec![Alpha(0), Alpha(0), ALPHA_EXP[1], ALPHA_EXP[2]]) *
        GenPoly(vec![ALPHA_EXP[1], ALPHA_EXP[1]]),
        GenPoly(vec![Alpha(0), Alpha(0), ALPHA_EXP[2], ALPHA_EXP[27], ALPHA_EXP[3]])
    );
}

#[test]
fn test_genpoly_div_rem() {
    let lhs = GenPoly(vec![ALPHA_EXP[1], ALPHA_EXP[8], ALPHA_EXP[100]]);
    let rhs = GenPoly(vec![ALPHA_EXP[0], ALPHA_EXP[5]]);
    assert_eq!(
        lhs.div_rem(rhs),
        (
            GenPoly(vec![ALPHA_EXP[170], ALPHA_EXP[95]]),
            GenPoly(vec![ALPHA_EXP[157]])
        )
    );

    let lhs = GenPoly(vec![ALPHA_EXP[1], ALPHA_EXP[8], ALPHA_EXP[5]]);
    let rhs = GenPoly(vec![ALPHA_EXP[0], ALPHA_EXP[100]]);
    assert_eq!(
        lhs.div_rem(rhs),
        (
            GenPoly(vec![ALPHA_EXP[134], ALPHA_EXP[160]]),
            GenPoly(vec![ALPHA_EXP[251]])
        )
    );

    let lhs = GenPoly(vec![ALPHA_EXP[1], ALPHA_EXP[8], ALPHA_EXP[5]]);
    let rhs = GenPoly(vec![ALPHA_EXP[0], Alpha(0), ALPHA_EXP[100]]);
    assert_eq!(
        lhs.div_rem(rhs),
        (
            GenPoly(vec![ALPHA_EXP[160]]),
            GenPoly(vec![ALPHA_EXP[156], ALPHA_EXP[8]])
        )
    );
}

#[test]
fn test_genpoly_assign_alpha() {
    assert_eq!(
        GenPoly(vec![ALPHA_EXP[2], ALPHA_EXP[8], ALPHA_EXP[100]]).assign_alpha(ALPHA_EXP[2]),
        ALPHA_EXP[243]
    );

    assert_eq!(
        GenPoly(vec![ALPHA_EXP[2], ALPHA_EXP[8], ALPHA_EXP[100]]).assign_alpha(ALPHA_EXP[200]),
        ALPHA_EXP[71]
    );
}
