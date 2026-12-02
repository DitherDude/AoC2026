use std::collections::HashMap;

fn main() {
    let bytes = include_bytes!("inp.txt");
    // let bytes = include_bytes!("real.txt");
    let data = String::from_utf8_lossy(bytes);
    let data = data.trim();
    let data = rearrange(data);
    let mut s = 0u32;
    let mut c = 0;
    for b in data.chars() {
        let i = to_int(b);
        let mut dist = if c < i {
            ((c - i) % 6).abs()
        } else {
            ((6 + i - c) % 6).abs()
        };
        if dist == 0 {
            dist = 6;
        }
        c = (c + dist) % 6;
        // dbg!(dist);
        // dbg!(c);
        s += dist as u32;
    }
    println!("{s}");
}

fn rearrange(inp: &str) -> String {
    let mut set: HashMap<char, u32> = HashMap::new();
    let len = inp.len();
    for b in inp.chars() {
        let i = to_int(b);
        if let Some(v) = set.get_mut(&b) {
            *v += 1u32;
        } else {
            set.insert(b, 1);
        }
    }
    let mut s = String::with_capacity(len);
    for x in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let n = set.get(&x).unwrap_or(&0);
        for _ in 0..*n {
            s.push(x);
        }
    }
    s
}

fn to_int(chr: char) -> i8 {
    match chr {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}
