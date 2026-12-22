use std::{
  cmp::Reverse,
  collections::{BinaryHeap, HashMap, HashSet, VecDeque},
  fs,
  ops::Add,
  time::Instant,
};

use itertools::Itertools;

fn main() {
  let input = fs::read_to_string("data/day12.txt").expect("Unable to load input file");

  let start = Instant::now();
  let ans = part1(&input);
  println!("Part 1 time: {:.2?}", start.elapsed());
  println!("Part 1 ans: {}", ans);
}

fn part1(input: &str) -> u64 {
  let mut recursives = HashMap::new();
  let mut mundanes = HashMap::new();
  input.split("\n\n\n").for_each(|room| {
    let mut s = room.split("\n\n");
    let room_name = s.next().unwrap().chars().nth(6).unwrap();
    let recursive = parse_room(s.next().unwrap());
    let mundane = parse_room(s.next().unwrap());

    recursives.insert(room_name, recursive);
    mundanes.insert(room_name, mundane);
  });

  solve(&recursives, &mundanes, 8)
}

// ---------------------------------------------------------------- utils

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
struct Point(i64, i64);
const UP: Point = Point(0, -1);
const DOWN: Point = Point(0, 1);
const RIGHT: Point = Point(1, 0);
const LEFT: Point = Point(-1, 0);
const DIRS: [Point; 4] = [UP, DOWN, LEFT, RIGHT];

impl Add for Point {
  type Output = Point;

  fn add(self, other: Point) -> Point {
    Point(self.0 + other.0, self.1 + other.1)
  }
}

type Room = HashMap<Point, char>;

fn parse_room(input: &str) -> Room {
  input
    .lines()
    .enumerate()
    .map(|(y, line)| {
      line
        .chars()
        .enumerate()
        .map(|(x, c)| (Point(x as i64, y as i64), c))
        .collect::<Vec<(Point, char)>>()
    })
    .flatten()
    .collect::<Room>()
}

fn astar(area: &Room, start: Point, end: Point) -> Option<u64> {
  let mut q = VecDeque::new();
  let mut seen = HashSet::new();
  q.push_back((start, 0));

  while let Some((p, dist)) = q.pop_front() {
    if p == end {
      return Some(dist);
    }

    if seen.contains(&p) {
      continue;
    }

    if let Some('.') = area.get(&p) {
      seen.insert(p);
      DIRS
        .iter()
        .for_each(|dir| q.push_back((p + *dir, dist + 1)));
    }
  }
  None
}

/// width of a square room
fn side(room: &Room) -> i64 {
  room.keys().map(|p| p.0).max().unwrap() + 1
}

// ------------------------------------------------------ reducing rooms

/// A room reduced to its four doors. Door i is on the side DIRS[i]
/// (0 = up, 1 = down, 2 = left, 3 = right), the opposite door is i ^ 1.
/// (from_door, to_door) -> steps; a missing key means there is no way.
type Links = HashMap<(usize, usize), u64>;
type Rooms = HashMap<char, Links>;

/// door tiles of a mundane room, in DIRS order
fn doors(room: &Room) -> [Point; 4] {
  let last = side(room) - 1;
  let mid = last / 2;
  [
    Point(mid, 0),
    Point(mid, last),
    Point(0, mid),
    Point(last, mid),
  ]
}

/// level 0: every mundane room becomes one tile
fn mundane_links(mundanes: &HashMap<char, Room>) -> Rooms {
  mundanes
    .iter()
    .map(|(&name, room)| {
      let doors = doors(room);
      let mut links = Links::new();
      for [a, b] in (0..4).array_combinations() {
        if let Some(dist) = astar(room, doors[a], doors[b]) {
          links.insert((a, b), dist);
          links.insert((b, a), dist);
        }
      }
      (name, links)
    })
    .collect()
}

/// one level up: every recursive room is an n x n layout of already
/// reduced rooms, and becomes a single reduced room itself
fn lift(prev: &Rooms, recursives: &HashMap<char, Room>) -> Rooms {
  recursives
    .iter()
    .map(|(&name, layout)| (name, lift_room(prev, layout)))
    .collect()
}

fn lift_room(prev: &Rooms, layout: &Room) -> Links {
  let n = side(layout);
  // the p-th child along a side of the layout
  let boundary = |door: usize, p: i64| match door {
    0 => Point(p, 0),
    1 => Point(p, n - 1),
    2 => Point(0, p),
    _ => Point(n - 1, p),
  };
  let on_side = |c: Point, door: usize| match door {
    0 => c.1 == 0,
    1 => c.1 == n - 1,
    2 => c.0 == 0,
    _ => c.0 == n - 1,
  };

  let mut links = Links::new();
  for from in 0..4 {
    // Dijkstra from every door on this side at once.
    // A node is a door of one child room.
    let mut best: HashMap<(Point, usize), u64> = HashMap::new();
    let mut heap = BinaryHeap::new();
    for p in 0..n {
      let c = boundary(from, p);
      best.insert((c, from), 0);
      heap.push(Reverse((0, c, from)));
    }

    while let Some(Reverse((d, c, door))) = heap.pop() {
      if d > best[&(c, door)] {
        continue;
      }
      let mut next = vec![];
      // through the door into the neighbouring child
      let neighbour = c + DIRS[door];
      if layout.contains_key(&neighbour) {
        next.push(((neighbour, door ^ 1), d + 1));
      }
      // across this child
      for (&(a, b), &cost) in &prev[&layout[&c]] {
        if a == door {
          next.push(((c, b), d + cost));
        }
      }
      for (node, nd) in next {
        if best.get(&node).map_or(true, |&b| nd < b) {
          best.insert(node, nd);
          heap.push(Reverse((nd, node.0, node.1)));
        }
      }
    }

    // cheapest way to any door on each other side
    for to in (0..4).filter(|&t| t != from) {
      let cheapest = best
        .iter()
        .filter(|((c, door), _)| *door == to && on_side(*c, to))
        .map(|(_, &d)| d)
        .min();
      if let Some(d) = cheapest {
        links.insert((from, to), d);
      }
    }
  }
  links
}

/// left to right through room T after the given number of expansions
fn solve(
  recursives: &HashMap<char, Room>,
  mundanes: &HashMap<char, Room>,
  expansions: usize,
) -> u64 {
  let mut rooms = mundane_links(mundanes);
  for _ in 0..=expansions {
    rooms = lift(&rooms, recursives);
  }
  rooms[&'T'][&(2, 3)]
}
