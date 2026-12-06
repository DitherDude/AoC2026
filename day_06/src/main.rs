fn main() {
    // let data = include_str!("inp.txt");
    let data = include_str!("real.txt");
    let data = data.trim();
    let mut s: Vec<Light> = Vec::new();
    let mut lines: Vec<_> = data.lines().collect();
    lines.sort_by_key(|a| a.len());
    for line in data.lines() {
        let (n, rem) = line.split_once('-').unwrap();
        let n: u32 = n.parse().unwrap();
        let mut bits = Vec::with_capacity(4);
        for bit in rem.split(',') {
            let bit: u32 = bit.parse().unwrap();
            bits.push(bit);
        }
        s.push(Light {
            center: n,
            sides: bits,
        });
        // create_new(&mut s, n, bits);
        // let mut full = bits.len() == 4;
        // s.iter_mut().filter(|x| x.contains(n)).for_each(|x| {
        //     if !full && !bits.contains(&x.center) {
        //         bits.push(x.center);
        //         full = bits.len() == 4;
        //     }
        // });
        // for x in &bits {
        //     if let Some(light) = s.iter_mut().find(|y| y.center == *x) {
        //         light.apply(*x);
        //     }
        // }
        // s.push(Light {
        //     center: n,
        //     sides: bits,
        //     full,
        // });
    }
    let mut lights: Vec<Light> = Vec::new();
    for light in s {
        let mut sides = light.sides;
        for side in &sides {
            if let Some(s_light) = lights.iter_mut().find(|x| x.center == *side) {
                if !s_light.contains(light.center) {
                    s_light.apply(light.center);
                }
            } else {
                lights.push(Light {
                    center: *side,
                    sides: vec![light.center],
                });
            }
        }
        lights
            .iter()
            .filter(|x| x.contains(light.center))
            .for_each(|x| {
                if !sides.contains(&x.center) {
                    sides.push(x.center);
                }
            });
        if let Some(s_light) = lights.iter_mut().find(|x| x.center == light.center) {
            for s in sides {
                if !s_light.contains(s) {
                    s_light.apply(s);
                }
            }
        } else {
            lights.push(Light {
                center: light.center,
                sides,
            });
        }
    }
    let sqrt: usize = (lights.len() as f64).sqrt() as usize;
    let max = sqrt * 2 - 1;
    let cnrs: Vec<_> = lights.iter().filter(|x| x.sides.len() == 2).collect();
    let mut paths = Vec::new();
    let cnr_1 = lights
        .iter()
        .position(|x| x.center == cnrs[0].center)
        .unwrap();
    let chain_1 = chain(&lights, cnr_1, &[], cnrs[1].center, &mut paths, max);
    paths.clear();
    let chain_2 = chain(&lights, cnr_1, &[], cnrs[2].center, &mut paths, max);
    paths.clear();
    let chain_3 = chain(&lights, cnr_1, &[], cnrs[3].center, &mut paths, max);
    println!("{chain_1:?} {chain_2:?} {chain_3:?}");
    let cnr_1 = lights
        .iter()
        .position(|x| x.center == cnrs[1].center)
        .unwrap();
    paths.clear();
    let chain_1 = chain(&lights, cnr_1, &[], cnrs[0].center, &mut paths, max);
    paths.clear();
    let chain_2 = chain(&lights, cnr_1, &[], cnrs[2].center, &mut paths, max);
    paths.clear();
    let chain_3 = chain(&lights, cnr_1, &[], cnrs[3].center, &mut paths, max);

    // println!("{:?}", s.iter().filter(|x| x.is_cnr()).collect::<Vec<_>>());
    println!("{chain_1:?} {chain_2:?} {chain_3:?}");
}

fn chain(
    lights: &[Light],
    idx: usize,
    prior: &[u32],
    to: u32,
    paths: &mut Vec<(u32, usize)>,
    max: usize,
) -> Option<u32> {
    let light = &lights[idx];
    let mut prior = prior.to_vec();
    prior.push(light.center);
    if light
        .sides
        .iter()
        .fold(0, |acc, x| acc + i32::from(prior.contains(x)))
        > 1
    {
        return None;
    }
    let len = prior.len();
    if let Some(path) = paths.iter_mut().find(|x| x.0 == light.center) {
        if path.1 > len {
            path.1 = len;
        } else {
            return None;
        }
    } else {
        paths.push((light.center, len));
    }
    if len > 2 {
        let sister = prior[len - 3];
        let mut found = false;
        let neighbours = light.sides.iter().filter(|x| **x != prior[len - 2]);
        for neighbour in neighbours {
            if lights
                .iter()
                .find(|x| x.center == *neighbour)
                .is_some_and(|x| x.sides.contains(&sister))
            {
                found = true;
            }
        }
        if !found {
            return None;
        }
    }
    if len > max || light.sides.len() < 4 && (len > 2 && len < max - 1) {
        return None;
    } else if len == max && light.center == to {
        return Some(prior[max / 2]);
    }
    for side in &light.sides {
        if !prior.contains(side) {
            match chain(
                lights,
                lights.iter().position(|x| x.center == *side).unwrap(),
                &prior,
                to,
                paths,
                max,
            ) {
                Some(x) => return Some(x),
                // Err(x) if x != 0 => not.push(x),
                _ => {}
            }
        }
    }
    None
}

#[derive(Debug)]
struct Light {
    center: u32,
    sides: Vec<u32>,
}

impl Light {
    pub fn apply(&mut self, side: u32) {
        if !self.contains(side) {
            self.sides.push(side);
        }
    }
    pub fn contains(&self, side: u32) -> bool {
        self.sides.contains(&side)
    }
}
