use reed_solomon::*;

fn main() {
    let alpha_table = Alpha::generate_alpha_exp_table();

    // dbg!(alpha_table);
    for i in 0..=u8::MAX as usize {
        println!("{:3} {:08b}", i, alpha_table[i].0);
    }

}
