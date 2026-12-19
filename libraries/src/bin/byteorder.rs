use byteorder::{BigEndian, ByteOrder, LittleEndian};

fn main() {
    let mut b = [0u8; 4];
    BigEndian::write_u32(&mut b, 0x01020304);
    println!("{} {}", b[0], LittleEndian::read_u32(&b));
}
