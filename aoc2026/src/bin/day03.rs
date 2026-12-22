use std::{cmp::min, collections::HashSet, fs, time::Instant};

fn main() {
  let input = fs::read_to_string("data/day03.txt").expect("Unable to load input file");

  let part1_start = Instant::now();
  let part1_ans = part1(&input);
  println!("Part 1 time: {:.2?}", part1_start.elapsed());
  println!("Part 1 ans: {:?}", part1_ans);

  let part2_start = Instant::now();
  let part2_ans = part2(&input);
  println!("Part 2 time: {:.2?}", part2_start.elapsed());
  println!("Part 2 ans: {:?}", part2_ans);
}

fn part1(input: &str) -> u64 {
  let trees: HashSet<(usize, usize)> = input
    .lines()
    .enumerate()
    .map(|(x, line)| {
      line
        .chars()
        .enumerate()
        .filter(|(_, c)| *c == '#')
        .map(move |(y, _)| (x, y))
    })
    .flatten()
    .collect();

  trees
    .iter()
    .map(|tree| count_squares(&trees, *tree))
    .sum::<u64>()
}

fn part2(input: &str) -> u64 {
  let trees: HashSet<(usize, usize)> = input
    .lines()
    .enumerate()
    .map(|(x, line)| {
      line
        .chars()
        .enumerate()
        .filter(|(_, c)| *c == '#')
        .map(move |(y, _)| (x, y))
    })
    .flatten()
    .collect();

  trees
    .iter()
    .map(|tree| count_squares2(&trees, *tree))
    .sum::<u64>()
}

fn count_squares(forest: &HashSet<(usize, usize)>, tree: (usize, usize)) -> u64 {
  let max_x = forest.iter().map(|(x, _)| x).max().unwrap();
  let max_y = forest.iter().map(|(_, y)| y).max().unwrap();
  let limit = min(max_x, max_y);

  let mut squares = 0;
  for i in 1..limit - tree.0 + 1 {
    let a = (tree.0 + i, tree.1 + i);
    let b = (tree.0 + i, tree.1);
    let c = (tree.0, tree.1 + i);

    if forest.contains(&a) && forest.contains(&b) && forest.contains(&c) {
      squares += 1;
    }
  }

  squares
}

fn count_squares2(forest: &HashSet<(usize, usize)>, tree: (usize, usize)) -> u64 {
  let max_x = forest.iter().map(|(x, _)| x).max().unwrap() - tree.0;
  let max_y = forest.iter().map(|(_, y)| y).max().unwrap() - tree.1;
  let limit = max_x + max_y;

  let mut squares = 0;
  for i in 1..limit {
    for j in 0..i {
      let i = i - j;

      if tree.0 < j {
        continue;
      }

      let a = (tree.0 + i, tree.1 + j);
      let b = (a.0 - j, a.1 + i);
      let c = (b.0 - i, b.1 - j);

      if forest.contains(&a) && forest.contains(&b) && forest.contains(&c) {
        squares += 1;
      }
    }
  }

  squares
}
