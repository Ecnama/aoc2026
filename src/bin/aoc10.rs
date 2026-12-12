use std::{
    collections::{HashMap, HashSet, VecDeque},
    env, fs,
    path::Path,
};

type Pos = (usize, usize);

#[derive(Debug)]
struct Graph {
    adj: HashMap<Pos, HashSet<Pos>>,
    bot: Pos,
    shelter: Pos,
}

impl Graph {
    fn new() -> Self {
        Graph {
            adj: HashMap::new(),
            bot: (0, 0),
            shelter: (0, 0),
        }
    }

    fn shortest_path_len(&self, start: Pos, end: Pos) -> u64 {
        let mut seen = HashSet::new();
        let mut queue = VecDeque::from([(start, 0)]);
        while let Some((node, dist)) = queue.pop_front() {
            if node == end {
                return dist;
            }
            seen.insert(node);
            self.adj[&node]
                .difference(&seen)
                .for_each(|&p| queue.push_back((p, dist + 1)));
        }
        u64::MAX
    }
}

fn explore_area(grid: &Vec<Vec<char>>, graph: &mut Graph, x: usize, y: usize) {
    for pos in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
        if graph.adj.contains_key(&pos) {
            continue;
        }
        match grid[pos.1][pos.0] {
            '.' | 'S' => {
                if grid[pos.1][pos.0] == 'S' {
                    graph.shelter = pos;
                }
                graph.adj.entry((x, y)).or_default().insert(pos);
                graph.adj.entry(pos).or_default().insert((x, y));
                explore_area(grid, graph, pos.0, pos.1);
            }
            _ => (),
        }
    }
}

fn build_region_graphs(grid: Vec<Vec<char>>) -> Vec<Graph> {
    let mut res = Vec::new();
    let height = grid.len();
    let width = grid[0].len();
    for y in 0..height {
        for x in 0..width {
            if grid[y][x] == '@' {
                let mut graph = Graph::new();
                graph.bot = (x, y);
                explore_area(&grid, &mut graph, x, y);
                res.push(graph);
            }
        }
    }
    res
}

fn part1(input: &str) -> u64 {
    let graphs: Vec<Vec<Graph>> = input
        .split("\n\n")
        .map(|region: &str| {
            build_region_graphs(region.lines().map(|l: &str| l.chars().collect()).collect())
        })
        .collect();
    graphs.iter().fold(1, |acc: u64, region: &Vec<Graph>| {
        acc * region.iter().fold(0, |acc: u64, g: &Graph| {
            acc + g.shortest_path_len(g.bot, g.shelter)
        })
    })
}

fn part2(input: &str) -> u64 {
    0
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        panic!("Usage: cargo run --bin <solution_bin_target> -- <input_file>")
    }

    let input: String = fs::read_to_string(Path::new(&args[1]))
        .expect(&format!("Couldn't read input file {}", args[1]));

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
