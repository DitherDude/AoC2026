use std::collections::HashMap;

fn main() {
    let bytes = include_bytes!("real.txt");
    let lines = String::from_utf8_lossy(bytes);
    let lines = lines.trim().split('\n');
    let mut pairs: Vec<(u32, u8)> = Vec::new();
    for line in lines {
        let num: u32 = line.trim().parse().unwrap();
        if let Some(val) = pairs.iter_mut().find(|x| x.0 == num) {
            val.1 += 1;
        } else {
            pairs.push((num, 1));
        }
    }
    pairs.sort_by_key(|x| x.1);
    // let rev: Vec<_> = pairs.iter().rev().collect();
    let rev = pairs;
    println!("{}", rev[0].0 * rev[1].0 * rev[2].0);
}
