use std::{env, fs, path::Path};

fn get_neighbours(grid: &Vec<Vec<char>>, x: usize, y: usize) -> [u8; 4] {
    let width: usize = grid[0].len();
    let height: usize = grid.len();
    let mut dirs: [u8; 4] = [0; 4];
    if let Some(prev_x) = x.checked_sub(1) {
        match grid[y][prev_x] {
            '#' | '7' | 'J' | '|' => dirs[0] = 1,
            '-' | 'F' | 'L' => dirs[0] = 2,
            '.' => (),
            _ => unreachable!(),
        }
    } else {
        dirs[0] = 1;
    }
    if x + 1 < width {
        match grid[y][x + 1] {
            '#' | 'F' | 'L' | '|' => dirs[1] = 1,
            '-' | '7' | 'J' => dirs[1] = 2,
            '.' => (),
            _ => unreachable!(),
        }
    } else {
        dirs[1] = 1;
    }
    if let Some(prev_y) = y.checked_sub(1) {
        match grid[prev_y][x] {
            '#' | 'L' | 'J' | '-' => dirs[2] = 1,
            '|' | 'F' | '7' => dirs[2] = 2,
            '.' => (),
            _ => unreachable!(),
        }
    } else {
        dirs[2] = 1;
    }
    if y + 1 < height {
        match grid[y + 1][x] {
            '#' | 'F' | '7' | '-' => dirs[3] = 1,
            '|' | 'L' | 'J' => dirs[3] = 2,
            '.' => (),
            _ => unreachable!(),
        }
    } else {
        dirs[3] = 1;
    }
    dirs
}

fn partially_repair(grid: &mut Vec<Vec<char>>) {
    let width: usize = grid[0].len();
    let height: usize = grid.len();
    let mut changed = true;
    while changed {
        changed = false;
        for y in 0..height {
            for x in 0..width {
                if grid[y][x] != '.' {
                    continue;
                }
                let dirs = get_neighbours(grid, x, y);
                grid[y][x] = match dirs {
                    [1, 1, _, _] | [_, _, 2, 2] => {
                        changed = true;
                        '|'
                    }
                    [_, _, 1, 1] | [2, 2, _, _] => {
                        changed = true;
                        '-'
                    }
                    [1, _, 1, _] | [_, 2, _, 2] => {
                        changed = true;
                        'F'
                    }
                    [_, 1, 1, _] | [2, _, _, 2] => {
                        changed = true;
                        '7'
                    }
                    [1, _, _, 1] | [_, 2, 2, _] => {
                        changed = true;
                        'L'
                    }
                    [_, 1, _, 1] | [2, _, 2, _] => {
                        changed = true;
                        'J'
                    }
                    _ => '.',
                };
            }
        }
    }
}

fn print_duration(grid: &Vec<Vec<char>>) -> u64 {
    grid.iter().enumerate().fold(0, |acc_y, (y, v)| {
        acc_y
            + v.iter().enumerate().fold(0, |acc_x, (x, c)| match c {
                '|' => acc_x + 2 * (1 + y + x * 1000),
                '-' => acc_x + 3 * (1 + y + x * 1000),
                'F' => acc_x + 5 * (1 + y + x * 1000),
                '7' => acc_x + 7 * (1 + y + x * 1000),
                'L' => acc_x + 11 * (1 + y + x * 1000),
                'J' => acc_x + 13 * (1 + y + x * 1000),
                _ => acc_x,
            })
    }) as u64
}

fn part1(input: &str) -> u64 {
    let mut grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    partially_repair(&mut grid);
    print_duration(&grid)
}

fn part2(input: &str) -> u64 {
    let mut grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    partially_repair(&mut grid);
    print_duration(&grid)
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        panic!("Usage: cargo run --bin <solution_bin_target> -- <input_file>")
    }

    let input: String = fs::read_to_string(Path::new(&args[1]))
        .expect(&format!("Couldn't read input file {}", args[1]));

    //let input = "...#..\n......\nF...F.\nL..7..\n......\n...#..";
    //let input = "F-7\n|#|\nL-J";
    //let input = "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........";

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
