use reed_solomon::*;

fn main() {
    let version = Rmqr::new(15, 77, EcLevel::H);
    let mut canvas = Canvas::new(&version);

    // let data = bitvec![u8, Msb0; 0,0,1,0,1,1,1,0, 0,0,0,0,0,1,1,0, 0,0,1,0,1,0,1,1, 0,0,1,0,1,1,0,0, 0,0,0,0,0,0,0,0]; // 0123456 in numeric mode
    let data = encode_byte_segment(&version, "Hello World.".as_bytes());

    version.draw_frame(&mut canvas);
    version.draw_format_information(&mut canvas);
    version.draw_encoding_region(&mut canvas, &data);
    println!("{}", canvas);
}
