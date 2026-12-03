fn _main_1() {
    let data = include_str!("real.txt");
    // let data = include_str!("inp.txt");
    let data = data.trim();
    let mut grid: Vec<Vec<bool>> = Vec::with_capacity(data.lines().count());
    data.lines().for_each(|x| {
        let mut row = Vec::with_capacity(x.len());
        x.chars().for_each(|y| row.push(y == '#'));
        grid.push(row);
    });
    let mut s = 0;
    let mut i = 1;
    while i as u64 <= grid.len() as u64 {
        let mut x = 0;
        let mut y = 0;
        while let Some(far) = grid.get(x + i as usize) {
            while let Some(cnr) = far.get(y + i as usize) {
                let home = &grid[x as usize];
                let (tl, bl, tr, br) = (home[y], home[y + i as usize], far[y], cnr);
                if tl && bl && tr && *br {
                    // println!("{x}, {y}, {i}");
                    s += 1;
                }
                y += 1;
            }
            x += 1;
            y = 0;
        }
        i += 1;
    }
    println!("{s}");
}

fn main() {
    let data = include_str!("real.txt");
    // let data = include_str!("inp.txt");
    let data = data.trim();
    let mut grid: Vec<Vec<bool>> = Vec::with_capacity(data.lines().count());
    let mut lenn = 0;
    data.lines().for_each(|x| {
        if lenn == 0 {
            lenn = x.len();
        }
        let mut row = Vec::with_capacity(lenn);
        x.chars().for_each(|y| row.push(y == '#'));
        grid.push(row);
    });
    let mut s = 0;
    for y in 0..grid.len() - 1 {
        for x in 0..lenn - 1 {
            if grid[y][x] {
                for i in 1..grid.len() {
                    let mut ox = 1;
                    let mut oy = i - 1;
                    while ox <= i {
                        if *grid
                            .get(y + oy)
                            .and_then(|r| r.get(x + ox))
                            .unwrap_or(&false)
                        {
                            let oxx = if ox > oy {
                                Some(x + ox - oy)
                            } else {
                                x.checked_sub(oy - ox)
                            };
                            if let Some(oxx) = oxx
                                && *grid
                                    .get(y + oy + ox)
                                    .and_then(|r| r.get(oxx))
                                    .unwrap_or(&false)
                            {
                                if let Some(oyy) = x.checked_sub(oy)
                                    && *grid.get(y + ox).and_then(|r| r.get(oyy)).unwrap_or(&false)
                                {
                                    // println!("{x}, {y}, {ox}, {oy}");
                                    s += 1;
                                }
                            }
                        }
                        ox += 1;
                        oy = oy.saturating_sub(1);
                    }
                }
            }
        }
    }
    println!("{s}");
}
