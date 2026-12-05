use day4::*;
use std::io;

fn main() {
    let mut barcodes = Vec::new();
    let mut buf = String::new();
    let mut buf2 = String::new();
    while let Ok(n) = io::stdin().read_line(&mut buf)
        && n > 0
    {
        barcodes.push(String::from(buf.trim()));
        buf2.push_str(buf.trim());
        buf.clear();
    }

    println!(
        "The total number of required instructions is {}",
        solve(barcodes)
    );
    println!(
        "The fewest number of instructions required to reprint the single giant barcode is {}",
        solve_one(buf2)
    );
}
