use itertools::Itertools;
use num::{BigRational, Zero};
use std::fs;
use std::time::Instant;

fn main() {
  let input = fs::read_to_string("data/day24.txt").expect("Unable to load input file");

  let part1_start = Instant::now();
  let part1_ans = part1(&input);
  println!("Part 1 time: {:.2?}", part1_start.elapsed());
  println!("Part 1 ans: {:?}", part1_ans);

  let part2_start = Instant::now();
  let part2_ans = part2(&input);
  println!("Part 2 time: {:.2?}", part2_start.elapsed());
  println!("Part 2 ans: {:?}", part2_ans);
}

fn part1(input: &str) -> usize {
  let loweer_bound = 200000000000000.0;
  let upper_bound = 400000000000000.0;
  let hails = input.split("\n").map(|l| Hail::new(l)).collect::<Vec<_>>();

  hails
    .iter()
    .combinations(2)
    .map(|c| {
      let line1 = c[0].line_params();
      let line2 = c[1].line_params();
      (c[0], c[1], crossing_point(line1, line2))
    })
    .filter(|(hail, hail2, p)| {
      p.is_some()
        && p.unwrap().0 >= loweer_bound
        && p.unwrap().0 <= upper_bound
        && p.unwrap().1 >= loweer_bound
        && p.unwrap().1 <= upper_bound
        && hail.is_in_future(p.unwrap())
        && hail2.is_in_future(p.unwrap())
    })
    .count()
}

fn part2(input: &str) -> i128 {
  let hails = input.lines().map(parse_exact).collect::<Vec<_>>();

  // A rock (P, V) hits hail (p, v) iff (P - p) x (V - v) = 0.
  // Subtracting this equation for hails i and j cancels the P x V term:
  //   P x (vj - vi) + (pj - pi) x V = pj x vj - pi x vi
  // which is linear in P and V. Two pairs give 6 equations for 6 unknowns.
  let (p0, v0) = &hails[0];
  let mut rows = Vec::new();
  for (pj, vj) in &hails[1..] {
    let d = sub(vj, v0);
    let e = sub(pj, p0);
    let r = sub(&cross(pj, vj), &cross(p0, v0));
    let candidate = [
      [0, d[2], -d[1], 0, -e[2], e[1], r[0]],
      [-d[2], 0, d[0], e[2], 0, -e[0], r[1]],
      [d[1], -d[0], 0, -e[1], e[0], 0, r[2]],
    ];
    rows.extend(candidate);
    if rows.len() == 6 {
      if let Some(x) = solve(&rows) {
        return x[0] + x[1] + x[2];
      }
      rows.truncate(3);
    }
  }
  panic!("no solution found")
}

fn parse_exact(line: &str) -> ([i128; 3], [i128; 3]) {
  let n = line
    .split(['@', ','])
    .map(|x| x.trim().parse::<i128>().unwrap())
    .collect::<Vec<_>>();
  ([n[0], n[1], n[2]], [n[3], n[4], n[5]])
}

fn sub(a: &[i128; 3], b: &[i128; 3]) -> [i128; 3] {
  [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: &[i128; 3], b: &[i128; 3]) -> [i128; 3] {
  [
    a[1] * b[2] - a[2] * b[1],
    a[2] * b[0] - a[0] * b[2],
    a[0] * b[1] - a[1] * b[0],
  ]
}

/// Solves a 6x6 linear system (augmented rows) exactly with Gaussian elimination.
/// Returns None if the system is singular or the solution is not integral.
fn solve(rows: &[[i128; 7]]) -> Option<[i128; 6]> {
  let mut m = rows
    .iter()
    .map(|r| {
      r.iter()
        .map(|&x| BigRational::from_integer(x.into()))
        .collect::<Vec<_>>()
    })
    .collect::<Vec<_>>();
  let n = m.len();

  for col in 0..n {
    let pivot = (col..n).find(|&r| !m[r][col].is_zero())?;
    m.swap(col, pivot);
    for r in 0..n {
      if r != col && !m[r][col].is_zero() {
        let factor = &m[r][col] / &m[col][col];
        for c in col..=n {
          let delta = &factor * &m[col][c];
          m[r][c] -= delta;
        }
      }
    }
  }

  let mut x = [0; 6];
  for i in 0..n {
    let v = &m[i][n] / &m[i][i];
    if !v.is_integer() {
      return None;
    }
    x[i] = v.to_integer().try_into().ok()?;
  }
  Some(x)
}

fn crossing_point(line1: (f64, f64), line2: (f64, f64)) -> Option<(f64, f64)> {
  if line1.0 == line2.0 {
    return None;
  }

  let x = (line2.1 - line1.1) / (line1.0 - line2.0);
  let y = line1.0 * x + line1.1;

  Some((x, y))
}

#[derive(Debug)]
struct Hail {
  pos: (f64, f64, f64),
  vel: (f64, f64, f64),
}

impl Hail {
  fn new(input: &str) -> Hail {
    let input = input.replace(" @", ",");
    let mut splitted = input.split(", ");
    let pos = (
      splitted.next().unwrap().trim().parse::<f64>().unwrap(),
      splitted.next().unwrap().trim().parse::<f64>().unwrap(),
      splitted.next().unwrap().trim().parse::<f64>().unwrap(),
    );
    let vel = (
      splitted.next().unwrap().trim().parse::<f64>().unwrap(),
      splitted.next().unwrap().trim().parse::<f64>().unwrap(),
      splitted.next().unwrap().trim().parse::<f64>().unwrap(),
    );
    Hail { pos, vel }
  }

  fn line_params(&self) -> (f64, f64) {
    let pos2 = (
      self.pos.0 + self.vel.0,
      self.pos.1 + self.vel.1,
      self.pos.2 + self.vel.2,
    );

    let a = (self.pos.1 - pos2.1) / (self.pos.0 - pos2.0);
    let b = self.pos.1 - a * self.pos.0;

    (a, b)
  }

  fn is_in_future(&self, p: (f64, f64)) -> bool {
    let x = (p.0 - self.pos.0) / self.vel.0;
    let y = (p.1 - self.pos.1) / self.vel.1;
    // let z = (p.2 - self.pos.2) / self.vel.2;

    // x == y && y == z && x > 0.0
    x > 0.0 && y > 0.0
  }
}
