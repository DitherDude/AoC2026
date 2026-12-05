fn main() {
    let data = include_str!("real.txt");
    // let data = include_str!("inp.txt");
    let mut bits = vec![Btn::None];
    for bit in data.trim().split(' ') {
        let bit: Vec<_> = bit.chars().collect();
        match bit {
            _ if bit[1] == 'b' => bits.push(Btn::Bksp),
            _ if bit[1] == 'o' => bits.push(Btn::Oct),
            x if bit[1] == '*' => bits.push(Btn::Mul(x[2].to_string().parse().unwrap())),
            x if bit[1] == '/' => bits.push(Btn::Div(x[2].to_string().parse().unwrap())),
            x if bit[2] == ']' => bits.push(Btn::Int(x[1].to_string().parse().unwrap())),
            _ => bits.push(Btn::Tform {
                from: bit[1].to_string().parse().unwrap(),
                to: bit[4].to_string().parse().unwrap(),
            }),
        }
    }
    let mut s = Vec::new();
    // for x in &bits {
    //     for y in &bits {
    //         for z in &bits {
    //             let res = x.tform(y.tform(z.tform(0)));
    //             if !s.contains(&res) {
    //                 s.push(res);
    //             }
    //         }
    //     }
    // }
    press(&bits, &mut s, 0);
    println!("{}", s.iter().sum::<u64>());
}

fn press(bits: &[Btn], s: &mut Vec<u64>, prior: u64) {
    for bit in bits {
        let val = bit.tform(prior);
        if val > 9999 {
            if !s.contains(&prior) {
                s.push(prior);
            }
        } else {
            if !s.contains(&val) {
                s.push(val);
                press(bits, s, val);
            }
        }
    }
}

enum Btn {
    Int(u64),
    Mul(u64),
    Div(u64),
    Tform { from: u64, to: u64 },
    Oct,
    Bksp,
    None,
}

impl Btn {
    fn tform(&self, inp: u64) -> u64 {
        match self {
            Self::Int(x) => inp * 10 + x,
            Self::Mul(x) => inp * x,
            Self::Div(x) => inp / x,
            Self::Tform { from, to } => {
                let nums = inp.to_string();
                let nums = nums.chars();
                let mut res = 0;
                for n in nums {
                    let n: u64 = n.to_string().parse().unwrap();
                    if n == *from {
                        res = res * 10 + to;
                    } else {
                        res = res * 10 + n;
                    }
                }
                res
            }
            Self::Oct => {
                let nums = inp.to_string();
                let len = &nums.len() - 1;
                let nums = nums.chars();
                let mut res = 0;
                // for (idx, n) in nums.enumerate() {
                //     let n: u64 = dbg!(n).to_string().parse().unwrap();
                //     let pow = len - idx;
                //     // res += dbg!(8u64.pow(pow as u32) * n);
                //     // res = res * 8 + n;
                //     let mut inp = inp;
                //     while inp >= 10 {
                //         inp -= 10;
                //         res += 8;
                //     }
                //     res += inp;
                // }
                let mut pow = 5;
                let mut inp = inp;
                while pow > 0 {
                    let pow_ = 8u64.pow(pow);
                    while inp >= pow_ {
                        inp -= pow_;
                        res += 10u64.pow(pow);
                    }
                    pow -= 1;
                }
                res += inp;
                res
            }
            Self::Bksp => inp / 10,
            Self::None => inp,
        }
    }
}
