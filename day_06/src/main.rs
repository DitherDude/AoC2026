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
    let mut grid = vec![vec![0; sqrt]; sqrt];
    let max = sqrt * 2 - 1;
    let mut cnrs: Vec<_> = lights
        .iter()
        .filter(|x| x.sides.len() == 2)
        .cloned()
        .collect();
    let cnr_1 = lights
        .iter()
        .position(|x| x.center == cnrs[0].center)
        .unwrap();
    let chain_1 = chain(&lights, cnr_1, &[], cnrs[3].center, &mut vec![], max).unwrap_or_default();
    for (idx, itm) in chain_1.iter().enumerate() {
        if idx % 2 == 0 {
            grid[idx / 2][idx / 2] = *itm;
        } else {
            // grid[idx / 2 + 1][idx / 2] = *itm;
        }
    }
    let cnr_2 = lights
        .iter()
        .position(|x| x.center == cnrs[1].center)
        .unwrap();
    let chain_2 = chain(&lights, cnr_2, &[], cnrs[2].center, &mut vec![], max).unwrap_or_default();
    for (idx, itm) in chain_2.iter().enumerate() {
        if idx % 2 == 0 {
            grid[sqrt - 1 - (idx / 2)][idx / 2] = *itm;
        } else {
            // grid[sqrt - 1 - (idx / 2)][idx / 2 + 1] = *itm;
        }
    }
    let mut side = sqrt;
    let mut ind = 0;
    while !lights.is_empty() {
        let mut edges: Vec<Light> = lights
            .iter()
            .filter(|x| x.sides.len() < 4)
            .cloned()
            .collect();
        lights.retain(|x| x.sides.len() == 4);
        let i_edges: Vec<_> = edges.iter().map(|x| x.center).collect();
        for edge in &mut edges {
            for x in &mut lights {
                x.sides.retain(|x| *x != edge.center);
            }
            edge.sides.retain(|x| i_edges.iter().any(|y| x == y));
        }
        // dbg!(&cnrs);
        // cnrs = dbg!(&edges)
        //     .iter()
        //     .filter(|x| cnrs.iter().any(|y| y.center == x.center))
        //     .cloned()
        //     .collect();
        // dbg!(&cnrs);
        let cnrs = [
            grid[ind][ind],
            grid[sqrt - ind - 1][sqrt - ind - 1],
            grid[ind][sqrt - ind - 1],
            grid[sqrt - ind - 1][ind],
        ];
        let c1 = chain_1
            .iter()
            .filter(|x| cnrs.iter().any(|y| y == *x))
            .collect::<Vec<_>>();
        let c2 = chain_2
            .iter()
            .filter(|x| cnrs.iter().any(|y| y == *x))
            .collect::<Vec<_>>();
        for c1 in c1 {
            for c2 in &c2 {
                if let Some(chain) = chain_edges(
                    &edges,
                    edges.iter().position(|x| x.center == *c1).unwrap(),
                    &[],
                    **c2,
                    side,
                ) {
                    if chain[0] == grid[ind][ind] {
                        if chain[side - 1] == grid[sqrt - ind - 1][ind] {
                            for (idx, c) in chain.iter().enumerate() {
                                grid[ind + idx][ind] = *c;
                            }
                        } else {
                            for (idx, c) in chain.iter().enumerate() {
                                grid[ind][ind + idx] = *c;
                            }
                        }
                    } else if chain[side - 1] == grid[sqrt - ind - 1][ind] {
                        for (idx, c) in chain.iter().enumerate() {
                            grid[sqrt - ind - 1][sqrt - ind - idx - 1] = *c;
                        }
                    } else {
                        for (idx, c) in chain.iter().enumerate() {
                            grid[sqrt - ind - idx - 1][sqrt - ind - 1] = *c;
                        }
                    }
                }
            }
        }
        side = side.saturating_sub(2);
        ind += 1;
    }
    disp(&grid);
    idx(&grid, 1);
    idx(&grid, 2);
    idx(&grid, 3);
    idx(&grid, 2026);
    // println!("{:?}", s.iter().filter(|x| x.is_cnr()).collect::<Vec<_>>());
    // println!("{grid:?}");
}

fn idx(grid: &[Vec<u32>], val: u32) {
    (0..grid.len()).for_each(|i| {
        let c = &grid[i];
        (0..c.len()).for_each(|j| {
            if c[j] == val {
                println!("{val}: {} {}", 20 + i, c.len() - j + 25);
            }
        });
    });
}

fn disp(grid: &[Vec<u32>]) {
    for row in grid {
        for cell in row {
            print!("{cell:04},");
        }
        println!();
    }
}

fn chain_edges(
    edges: &[Light],
    idx: usize,
    prior: &[u32],
    to: u32,
    max: usize,
) -> Option<Vec<u32>> {
    let mut prior = prior.to_vec();
    let light = &edges[idx];
    prior.push(light.center);
    if prior.len() > max {
        return None;
    } else if light.center == to {
        return Some(prior);
    }
    for side in &light.sides {
        if !prior.contains(side)
            && let Some(x) = chain_edges(
                edges,
                edges.iter().position(|x| x.center == *side).unwrap(),
                &prior,
                to,
                max,
            )
        {
            return Some(x);
        }
    }
    None
}

fn chain(
    lights: &[Light],
    idx: usize,
    prior: &[u32],
    to: u32,
    paths: &mut Vec<(u32, usize)>,
    max: usize,
) -> Option<Vec<u32>> {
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
        return Some(prior);
    }
    for side in &light.sides {
        if !prior.contains(side)
            && let Some(x) = chain(
                lights,
                lights.iter().position(|x| x.center == *side).unwrap(),
                &prior,
                to,
                paths,
                max,
            )
        {
            return Some(x);
        }
    }
    None
}

#[derive(Debug, Clone)]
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
