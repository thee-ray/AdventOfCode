use std::{
  collections::{HashMap, HashSet, VecDeque},
  fs,
  time::Instant,
};

fn main() {
  let input = fs::read_to_string("data/day06.txt").expect("Unable to load input file");

  let part1_start = Instant::now();
  let part1_ans = part1(&input);
  println!("Part 1 time: {:.2?}", part1_start.elapsed());
  println!("Part 1 ans: {:?}", part1_ans);

  let part2_start = Instant::now();
  let part2_ans = part2(&input);
  println!("Part 2 time: {:.2?}", part2_start.elapsed());
  println!("Part 2 ans: {},{}", part2_ans.0, part2_ans.1);
}

fn part1(input: &str) -> u64 {
  let mut grid = Grid::new();

  for line in input.lines() {
    let mut s = line.split("-");
    let head = s.next().unwrap().parse::<u64>().unwrap();
    s.next().unwrap().split(",").for_each(|x| {
      let tail = x.parse::<u64>().unwrap();
      grid.connect(head, tail);
    });
  }

  while grid.0.len() != 1 {
    for x in grid.edge() {
      grid.disconnect(x)
    }
  }

  grid.0.iter().next().unwrap().0.clone()
}

fn part2(input: &str) -> (u64, u64) {
  let mut grid = Grid::new();

  for line in input.lines() {
    let mut s = line.split("-");
    let head = s.next().unwrap().parse::<u64>().unwrap();
    s.next().unwrap().split(",").for_each(|x| {
      let tail = x.parse::<u64>().unwrap();
      grid.connect(head, tail);
    });
  }

  grid.locate(2026)
}

#[derive(Debug)]
struct Grid(HashMap<u64, Vec<u64>>);

impl Grid {
  fn new() -> Self {
    Self(HashMap::new())
  }

  fn connect(&mut self, x1: u64, x2: u64) {
    self.0.entry(x1).or_default().push(x2);
    self.0.entry(x2).or_default().push(x1);
  }

  fn edge(&self) -> Vec<u64> {
    self
      .0
      .iter()
      .filter(|(_, v)| v.len() < 4)
      .map(|(k, _)| k)
      .cloned()
      .collect()
  }

  fn dist(&self, x1: u64, x2: u64) -> u64 {
    let mut q: VecDeque<(u64, u64)> = VecDeque::new();
    q.push_back((x1, 0));
    let mut visited: HashSet<u64> = HashSet::new();
    visited.insert(x1);

    while let Some((p, dist)) = q.pop_front() {
      if p == x2 {
        return dist;
      }
      for &next in self.0.get(&p).into_iter().flatten() {
        if visited.insert(next) {
          q.push_back((next, dist + 1));
        }
      }
    }
    unreachable!();
  }

  fn locate(&self, id: u64) -> (u64, u64) {
    let m = ((self.0.len() as f64).sqrt() as u64)
      .checked_sub(1)
      .unwrap();

    let corners: Vec<u64> = self
      .0
      .iter()
      .filter(|(_, n)| n.len() == 2)
      .map(|(&p, _)| p)
      .collect();

    // two corners on the same side are exactly m apart
    let k = *corners.first().unwrap();
    let l = *corners
      .iter()
      .find(|&&c| c != k && self.dist(k, c) == m)
      .unwrap();

    let known = [(1u64, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let pts = known.map(|(_, p)| p);

    // distances from a corner to lights 1, 2, 3
    let from_corner = |c: u64| -> [u64; 3] {
      let mut d = [0u64; 3];
      for (i, (lid, _)) in known.iter().enumerate() {
        d[i] = self.dist(c, *lid);
      }
      d
    };

    // dist_to_corner = ca*x + cb*y + cc
    let (a1, b1, c1) = fit(pts, from_corner(k));
    let (a2, b2, c2) = fit(pts, from_corner(l));

    // distances from both corners to the light we're looking for
    let r1 = self.dist(k, id) as f64 - c1;
    let r2 = self.dist(l, id) as f64 - c2;

    // solve a1*x + b1*y = r1 and a2*x + b2*y = r2
    let det = a1 * b2 - b1 * a2;
    let x = (r1 * b2 - b1 * r2) / det;
    let y = (a1 * r2 - r1 * a2) / det;

    (x.round() as u64, y.round() as u64)
  }

  fn disconnect(&mut self, x: u64) {
    if let Some(neighbors) = self.0.remove(&x) {
      for n in neighbors {
        if let Some(values) = self.0.get_mut(&n) {
          values.retain(|&v| v != x);
        }
      }
    }
  }
}

fn det3(m: [[f64; 3]; 3]) -> f64 {
  m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
    - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
    + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

fn fit(pts: [(u64, u64); 3], d: [u64; 3]) -> (f64, f64, f64) {
  let m = pts.map(|(x, y)| [x as f64, y as f64, 1.0]);
  let d = d.map(|v| v as f64);
  let det = det3(m);
  let with_col = |col: usize| {
    let mut t = m;
    for i in 0..3 {
      t[i][col] = d[i];
    }
    det3(t) / det
  };
  (with_col(0), with_col(1), with_col(2))
}
