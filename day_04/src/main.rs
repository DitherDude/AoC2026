fn main() {
    // let data = include_str!("inp.txt");
    let data = include_str!("real.txt");
    let data: Vec<_> = data.chars().collect();
    let mut line = Vec::with_capacity(data.len());
    for x in data {
        if x != '\n' {
            line.push(x);
        }
    }
    let mut s = 0;
    // 'out: for line in data.lines() {
    let mut block: Vec<Option<char>> = Vec::new();
    let len = line.len();
    for i in 0..len {
        block.push(if line[i] == '?' { None } else { Some(line[i]) });
        if cmp(&block, &line[i + 1..]) {
            s += block.len();
            // continue 'out;
            break;
        }
    }
    // }
    println!("{s}");
}

fn cmp(block: &[Option<char>], rem: &[char]) -> bool {
    let mut block: Vec<_> = block.to_vec();
    let mut i = 0;
    let len = rem.len();
    let blen = block.len();
    while i < len {
        for x in 0..blen {
            let b_chr = block.get(x).unwrap_or(&None);
            let r_chr = rem
                .get(x + i)
                .map(|x| if *x == '?' { None } else { Some(x) })
                .flatten();
            if b_chr.as_ref() != r_chr {
                if b_chr.is_some() && r_chr.is_some() {
                    // dbg!(b_chr);
                    // dbg!(r_chr);
                    return false;
                } else if let Some(rchr) = r_chr {
                    block[x] = Some(*rchr);
                }
            }
        }
        i += blen;
    }
    // dbg!(block);
    true
}
