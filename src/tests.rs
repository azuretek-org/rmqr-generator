use super::*;
use bitvec::prelude::*;
use itertools::Itertools;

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
#[should_panic(expected = "Division by zero in GF(2^8)")]
fn test_alpha_div_by_zero() {
    let _ = ALPHA_EXP[0] / Alpha(0);
}

#[test]
fn test_polynomial_add() {
    assert_eq!(RsPolynomial(vec![Alpha(0)]) + RsPolynomial(vec![Alpha(0)]), RsPolynomial(vec![]));
    assert_eq!(RsPolynomial(vec![ALPHA_EXP[0]]) + RsPolynomial(vec![Alpha(0)]), RsPolynomial(vec![ALPHA_EXP[0]]));
    assert_eq!(RsPolynomial(vec![ALPHA_EXP[2]]) + RsPolynomial(vec![ALPHA_EXP[1]]), RsPolynomial(vec![ALPHA_EXP[26]]));
    assert_eq!(RsPolynomial(vec![Alpha(0), ALPHA_EXP[1]]) + RsPolynomial(vec![ALPHA_EXP[2]]), RsPolynomial(vec![ALPHA_EXP[2], ALPHA_EXP[1]]));
}

#[test]
fn test_polynomial_normalize() {
    let mut poly = RsPolynomial(vec![Alpha(0), ALPHA_EXP[1], Alpha(0), Alpha(0)]);
    poly.normalize();
    assert_eq!(poly, RsPolynomial(vec![Alpha(0), ALPHA_EXP[1]]));
}

#[test]
fn test_polynomial_mul() {
    assert_eq!(
        RsPolynomial(vec![Alpha(0), Alpha(0), ALPHA_EXP[1], ALPHA_EXP[2]]) * RsPolynomial(vec![ALPHA_EXP[1], ALPHA_EXP[1]]),
        RsPolynomial(vec![Alpha(0), Alpha(0), ALPHA_EXP[2], ALPHA_EXP[27], ALPHA_EXP[3]])
    );
}

#[test]
fn test_polynomial_div_rem() {
    let lhs = RsPolynomial(vec![ALPHA_EXP[1], ALPHA_EXP[8], ALPHA_EXP[100]]);
    let rhs = RsPolynomial(vec![ALPHA_EXP[0], ALPHA_EXP[5]]);
    assert_eq!(lhs.div_rem(&rhs), (RsPolynomial(vec![ALPHA_EXP[170], ALPHA_EXP[95]]), RsPolynomial(vec![ALPHA_EXP[157]])));

    let lhs = RsPolynomial(vec![ALPHA_EXP[1], ALPHA_EXP[8], ALPHA_EXP[5]]);
    let rhs = RsPolynomial(vec![ALPHA_EXP[0], ALPHA_EXP[100]]);
    assert_eq!(lhs.div_rem(&rhs), (RsPolynomial(vec![ALPHA_EXP[134], ALPHA_EXP[160]]), RsPolynomial(vec![ALPHA_EXP[251]])));

    let lhs = RsPolynomial(vec![ALPHA_EXP[1], ALPHA_EXP[8], ALPHA_EXP[5]]);
    let rhs = RsPolynomial(vec![ALPHA_EXP[0], Alpha(0), ALPHA_EXP[100]]);
    assert_eq!(lhs.div_rem(&rhs), (RsPolynomial(vec![ALPHA_EXP[160]]), RsPolynomial(vec![ALPHA_EXP[156], ALPHA_EXP[8]])));
}

#[test]
fn test_polynomial_assign_alpha() {
    assert_eq!(RsPolynomial(vec![ALPHA_EXP[2], ALPHA_EXP[8], ALPHA_EXP[100]]).assign_alpha(ALPHA_EXP[2]), ALPHA_EXP[243]);

    assert_eq!(RsPolynomial(vec![ALPHA_EXP[2], ALPHA_EXP[8], ALPHA_EXP[100]]).assign_alpha(ALPHA_EXP[200]), ALPHA_EXP[71]);
}

#[test]
fn test_polynomial_shl() {
    let poly = RsPolynomial(vec![ALPHA_EXP[1], ALPHA_EXP[2]]);
    assert_eq!(poly << 2, RsPolynomial(vec![Alpha(0), Alpha(0), ALPHA_EXP[1], ALPHA_EXP[2]]));
}

#[test]
fn test_polynomial_operands_not_mutated() {
    // 演算後もオペランドが変更されないことを確認
    let a = RsPolynomial(vec![ALPHA_EXP[1], ALPHA_EXP[2]]);
    let b = RsPolynomial(vec![ALPHA_EXP[3], ALPHA_EXP[4]]);
    let a_original = a.clone();
    let b_original = b.clone();

    // Add
    let _ = &a + &b;
    assert_eq!(a, a_original, "Add should not mutate left operand");
    assert_eq!(b, b_original, "Add should not mutate right operand");

    // Mul
    let _ = &a * &b;
    assert_eq!(a, a_original, "Mul should not mutate left operand");
    assert_eq!(b, b_original, "Mul should not mutate right operand");

    // div_rem
    let c: RsPolynomial = RsPolynomial(vec![ALPHA_EXP[1], ALPHA_EXP[8], ALPHA_EXP[100]]);
    let d = RsPolynomial(vec![ALPHA_EXP[0], ALPHA_EXP[5]]);
    let c_original = c.clone();
    let d_original = d.clone();

    let _ = c.div_rem(&d);
    assert_eq!(c, c_original, "div_rem should not mutate left operand");
    assert_eq!(d, d_original, "div_rem should not mutate right operand");

    // Div
    let _ = &c / &d;
    assert_eq!(c, c_original, "Div should not mutate left operand");
    assert_eq!(d, d_original, "Div should not mutate right operand");

    // Rem
    let _ = &c % &d;
    assert_eq!(c, c_original, "Rem should not mutate left operand");
    assert_eq!(d, d_original, "Rem should not mutate right operand");

    // Shl
    let e = RsPolynomial(vec![ALPHA_EXP[1], ALPHA_EXP[2]]);
    let e_original = e.clone();
    let _ = &e << 2;
    assert_eq!(e, e_original, "Shl should not mutate operand");
}

#[test]
#[allow(non_snake_case)]
fn test_I() {
    let I = RsPolynomial(vec![ALPHA_EXP[0], ALPHA_EXP[1], ALPHA_EXP[0], ALPHA_EXP[0]]);

    // let k = I.len(); // データコード語数
    // let t = 3; // 誤り訂正能力
    // let h = 2 * t; // 誤り訂正コード語数
    // let p = 0; // パディング
    // let n = k + h + p; // 総コード語数

    let h = 6; // 誤り訂正コード語数

    // JIS X 0510:2018 に準拠: G(x) = (x + α^0)(x + α^1)...(x + α^(h-1))
    let mut G = RsPolynomial(vec![ALPHA_EXP[0]]); // 1 から開始
    for exp in 0..h {
        G *= &RsPolynomial(vec![ALPHA_EXP[exp], ALPHA_EXP[0]]); // (x + α^exp)
    }
    dbg!(&G);

    let P = (&I << h) % G;
    // dbg!(&P);

    let C = (&I << h) + P;
    // dbg!(&C);

    // 符号語は G(x) の根 α^0, α^1, ..., α^(h-1) で 0 になる
    for exp in 0..h {
        let alpha = C.assign_alpha(ALPHA_EXP[exp]);
        assert_eq!(alpha, Alpha(0), "C(α^{}) should be 0", exp);
    }
}

#[test]
fn test_polynomial_generator_polynomial() {
    // JIS X 0510:2018 Annex A Fig A.1
    assert_eq!(RsPolynomial::generator_polynomial(2), RsPolynomial(vec![ALPHA_EXP[1], ALPHA_EXP[25], ALPHA_EXP[0]]));
    assert_eq!(
        RsPolynomial::generator_polynomial(5),
        RsPolynomial(vec![ALPHA_EXP[10], ALPHA_EXP[119], ALPHA_EXP[166], ALPHA_EXP[164], ALPHA_EXP[113], ALPHA_EXP[0]])
    );
    assert_eq!(
        RsPolynomial::generator_polynomial(7),
        RsPolynomial(vec![ALPHA_EXP[21], ALPHA_EXP[102], ALPHA_EXP[238], ALPHA_EXP[149], ALPHA_EXP[146], ALPHA_EXP[229], ALPHA_EXP[87], ALPHA_EXP[0]])
    );
    assert_eq!(
        RsPolynomial::generator_polynomial(68),
        RsPolynomial(vec![
            ALPHA_EXP[238],
            ALPHA_EXP[163],
            ALPHA_EXP[8],
            ALPHA_EXP[5],
            ALPHA_EXP[3],
            ALPHA_EXP[127],
            ALPHA_EXP[184],
            ALPHA_EXP[101],
            ALPHA_EXP[27],
            ALPHA_EXP[235],
            ALPHA_EXP[238],
            ALPHA_EXP[43],
            ALPHA_EXP[198],
            ALPHA_EXP[175],
            ALPHA_EXP[215],
            ALPHA_EXP[82],
            ALPHA_EXP[32],
            ALPHA_EXP[54],
            ALPHA_EXP[2],
            ALPHA_EXP[118],
            ALPHA_EXP[225],
            ALPHA_EXP[166],
            ALPHA_EXP[241],
            ALPHA_EXP[137],
            ALPHA_EXP[125],
            ALPHA_EXP[41],
            ALPHA_EXP[177],
            ALPHA_EXP[52],
            ALPHA_EXP[231],
            ALPHA_EXP[95],
            ALPHA_EXP[97],
            ALPHA_EXP[199],
            ALPHA_EXP[52],
            ALPHA_EXP[227],
            ALPHA_EXP[89],
            ALPHA_EXP[160],
            ALPHA_EXP[173],
            ALPHA_EXP[253],
            ALPHA_EXP[84],
            ALPHA_EXP[15],
            ALPHA_EXP[84],
            ALPHA_EXP[93],
            ALPHA_EXP[151],
            ALPHA_EXP[203],
            ALPHA_EXP[220],
            ALPHA_EXP[165],
            ALPHA_EXP[202],
            ALPHA_EXP[60],
            ALPHA_EXP[52],
            ALPHA_EXP[133],
            ALPHA_EXP[205],
            ALPHA_EXP[190],
            ALPHA_EXP[101],
            ALPHA_EXP[84],
            ALPHA_EXP[150],
            ALPHA_EXP[43],
            ALPHA_EXP[254],
            ALPHA_EXP[32],
            ALPHA_EXP[160],
            ALPHA_EXP[90],
            ALPHA_EXP[70],
            ALPHA_EXP[77],
            ALPHA_EXP[93],
            ALPHA_EXP[224],
            ALPHA_EXP[33],
            ALPHA_EXP[223],
            ALPHA_EXP[159],
            ALPHA_EXP[247],
            ALPHA_EXP[0]
        ])
    );
}

#[test]
fn test_polynomial_bch_apply() {
    assert_eq!(
        RsPolynomial(vec![
            Alpha(0),
            Alpha(0),
            Alpha(0),
            Alpha(0),
            Alpha(0),
            Alpha(0),
            Alpha(0),
            Alpha(0),
            Alpha(0),
            Alpha(0),
            Alpha(0),
            Alpha(0),
            ALPHA_EXP[0],
            ALPHA_EXP[0],
            ALPHA_EXP[0]
        ]) % RsPolynomial(vec![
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
            ALPHA_EXP[0]
        ]),
        RsPolynomial(vec![Alpha(0), Alpha(0), ALPHA_EXP[0], Alpha(0), ALPHA_EXP[0], Alpha(0), Alpha(0), ALPHA_EXP[0], Alpha(0), Alpha(0), ALPHA_EXP[0], ALPHA_EXP[0]])
    );
}

// #[test]
// fn test_polynomial_gcd() {
//     let lhs = Polynomial(vec![ALPHA_EXP[0]]);
//     let rhs = Polynomial(vec![ALPHA_EXP[0]]);
//     assert_eq!(
//         lhs.gcd(&rhs),
//         Polynomial(vec![ALPHA_EXP[0]])
//     );

//     let lhs = Polynomial(vec![ALPHA_EXP[1], ALPHA_EXP[0]]) * Polynomial(vec![ALPHA_EXP[2], ALPHA_EXP[0]]);
//     let rhs = Polynomial(vec![ALPHA_EXP[1], ALPHA_EXP[0]]) * Polynomial(vec![ALPHA_EXP[3], ALPHA_EXP[0]]);
//     assert_eq!(
//         lhs.gcd(&rhs),
//         Polynomial(vec![ALPHA_EXP[1], ALPHA_EXP[0]])
//     );
// }

#[test]
fn test_from_to_bitvec() {
    // Example of ISO/IEC 23941:2022 p.72 Annex I
    let original = bitvec![u8, Msb0; 0,0,1,0,1,1,1,0, 0,0,0,0,0,1,1,0, 0,0,1,0,1,0,1,1, 0,0,1,0,1,1,0,0, 0,0,0,0,0,0,0,0];
    let poly = RsPolynomial::from_bitvec(&original);
    let converted = poly.to_bitvec();
    assert_eq!(original, converted);
}
