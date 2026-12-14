use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    env, fs,
    path::Path,
};

type Pos = (usize, usize);

#[derive(Debug)]
struct Graph {
    adj: HashMap<Pos, HashSet<Pos>>,
    bot: Pos,
    shelter: Pos,
    dists: HashMap<Pos, u64>,
}

impl Graph {
    fn new() -> Self {
        Graph {
            adj: HashMap::new(),
            bot: (0, 0),
            shelter: (0, 0),
            dists: HashMap::new(),
        }
    }

    fn shortest_path_len(&self, start: Pos, end: Pos) -> u64 {
        let mut seen: HashSet<Pos> = HashSet::new();
        let mut queue: VecDeque<(Pos, u64)> = VecDeque::from([(start, 0)]);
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

    fn dists_to_shelter(&mut self) {
        let mut seen: HashSet<Pos> = HashSet::new();
        let mut queue: VecDeque<(Pos, u64)> = VecDeque::from([(self.shelter, 0)]);
        while let Some((node, dist)) = queue.pop_front() {
            self.dists.insert(node, dist);
            seen.insert(node);
            self.adj[&node]
                .difference(&seen)
                .for_each(|&p| queue.push_back((p, dist + 1)));
        }
    }
}

fn explore_area(grid: &[Vec<char>], graph: &mut Graph, x: usize, y: usize) {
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

fn build_region_graphs(grid: &[Vec<char>]) -> Vec<Graph> {
    let mut res: Vec<Graph> = Vec::new();
    let height: usize = grid.len();
    let width: usize = grid[0].len();
    for y in 0..height {
        for x in 0..width {
            if grid[y][x] == '@' {
                let mut graph: Graph = Graph::new();
                graph.bot = (x, y);
                explore_area(&grid, &mut graph, x, y);
                res.push(graph);
            }
        }
    }
    res
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Dir {
    N,
    S,
    E,
    W,
}

impl Dir {
    fn step(&self, pos: &Pos) -> Pos {
        match self {
            Dir::N => (pos.0, pos.1 - 1),
            Dir::S => (pos.0, pos.1 + 1),
            Dir::E => (pos.0 + 1, pos.1),
            Dir::W => (pos.0 - 1, pos.1),
        }
    }
}

fn heuristic(state: &[Pos], graphs: &[Graph]) -> u64 {
    state
        .iter()
        .zip(graphs)
        .map(|(pos, graph)| graph.dists[pos])
        .max()
        .unwrap_or(0)
}

fn lowest_shared_input_len(grid: &[Vec<char>], graphs: &[Graph]) -> u64 {
    let (bots, shelters): (Vec<Pos>, Vec<Pos>) = graphs
        .iter()
        .map(|graph| (graph.bot, graph.shelter))
        .unzip();
    let dirs: [Dir; 4] = [Dir::N, Dir::S, Dir::E, Dir::W];
    let mut queue: BinaryHeap<Reverse<(u64, u64, Vec<Pos>)>> =
        BinaryHeap::from([Reverse((heuristic(&bots, &graphs), 0, bots.clone()))]);
    let mut best: HashMap<Vec<Pos>, u64> = HashMap::from([(bots, 0)]);
    while let Some(Reverse((_, dist, state))) = queue.pop() {
        // dbg!(dist);
        if best.get(&state) != Some(&dist) {
            continue;
        }
        if state == shelters {
            return dist;
        }
        dirs.iter().for_each(|dir: &Dir| {
            let next_state: Vec<Pos> = state
                .iter()
                .map(|&bot| {
                    let new_pos = dir.step(&bot);
                    if grid[new_pos.1][new_pos.0] != '#' {
                        new_pos
                    } else {
                        bot
                    }
                })
                .collect();
            let next_dist: u64 = dist + 1;
            if best
                .get(&next_state)
                .map_or(true, |&known| next_dist < known)
            {
                best.insert(next_state.clone(), next_dist);
                let priority = next_dist + heuristic(&next_state, &graphs);
                queue.push(Reverse((priority, next_dist, next_state)));
            }
        })
    }
    u64::MAX
}

fn part1(input: &str) -> u64 {
    let graphs: Vec<Vec<Graph>> = input
        .split("\n\n")
        .map(|region: &str| {
            let grid: Vec<Vec<char>> = region.lines().map(|l| l.chars().collect()).collect();
            build_region_graphs(&grid)
        })
        .collect();
    graphs.iter().fold(1, |acc: u64, region: &Vec<Graph>| {
        acc * region.iter().fold(0, |acc: u64, g: &Graph| {
            acc + g.shortest_path_len(g.bot, g.shelter)
        })
    })
}

fn part2(input: &str) -> u64 {
    input
        .split("\n\n")
        .map(|region| {
            let grid: Vec<Vec<char>> = region.lines().map(|l| l.chars().collect()).collect();
            let mut graphs: Vec<Graph> = build_region_graphs(&grid);
            graphs.iter_mut().for_each(|graph| graph.dists_to_shelter());
            lowest_shared_input_len(&grid, &graphs)
        })
        .product()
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
