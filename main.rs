use dialoguer::Select;
use std::{cmp::Reverse, collections::{BinaryHeap, HashMap, HashSet}, error::Error, fmt}; // io::{self, IsTerminal, Read}};

enum Answer { Num(u128), Coord(i64, i64), Text(String) }

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Num(n) => write!(f, "{n}"),
            Self::Coord(x, y) => write!(f, "{x},{y}"),
            Self::Text(s) => f.write_str(s),
        }
    }
}

type Solver = fn(&[u8]) -> Result<Answer, Box<dyn Error>>;
const SHED_INPUT: &str = "input.txt";
const FARMLAND_INPUT: &str = "input-day2.txt";
const SQUARES_INPUT: &str = "input-day3.txt";
const BARCODE_INPUT: &str = "input-day4.txt";
const MICROWAVE_INPUT: &str = "input-day5.txt";
const AIRFIELD_INPUT: &str = "input-day6.txt";
const LAVA_INPUT: &str = "input-day7.txt";
const WORD_PASS_INPUT: &str = "input-day8.txt";
const PARLOR_INPUT: &str = "input-day9.txt";
const ICY_EXPANSE_INPUT: &str = "input-day10.txt";
const WAREHOUSE_INPUT: &str = "input-day11.txt";
const WORKSHOP_INPUT: &str = "input-day12.txt";
const MOST_COMMON_COUNT: usize = 3;
const LEAST_COMMON_COUNT: usize = 3;
const MICROWAVE_PRESSES: usize = 3;
const AIRFIELD_ANCHORS: [(i64, i64); 3] = [(47, 30), (29, 59), (56, 35)];
const AIRFIELD_TARGET: usize = 2026;
const SHOVEL_TARGET: &str = "SHOVEL";
const X_TARGET: &str = "X";
const WORD_PASS_OFFSET: u128 = 100_000_000_000_000;
const OPTIONS: &[(&str, &str, Solver)] = &[
    ("Day 1 - Dusty Shed, Most common", SHED_INPUT, |input| common_ids_product(input, true, MOST_COMMON_COUNT)),
    ("Day 1 - Dusty Shed, Least common", SHED_INPUT, |input| common_ids_product(input, false, LEAST_COMMON_COUNT)),
    ("Day 2 - Fulminating Farmland, Current Waypoints", FARMLAND_INPUT, |input| robot_distance(input, false)),
    ("Day 2 - Fulminating Farmland, Longest Waypoints", FARMLAND_INPUT, |input| robot_distance(input, true)),
    ("Day 3 - Foggy Forest, Squares", SQUARES_INPUT, |input| count_squares(input, false)),
    ("Day 3 - Foggy Forest, Squares (Rotated)", SQUARES_INPUT, |input| count_squares(input, true)),
    ("Day 4 - Perilous Pier, Printer Instructions", BARCODE_INPUT, |input| barcode_instructions(input, false)),
    ("Day 4 - Perilous Pier, Printer Instructions (Giant Barcode)", BARCODE_INPUT, |input| barcode_instructions(input, true)),
    ("Day 5 - Rhythmic Factory, Reachable Sum", MICROWAVE_INPUT, |input| microwave_sum(input, Some(MICROWAVE_PRESSES))),
    ("Day 5 - Rhythmic Factory, Reachable Sum (Unlimited)", MICROWAVE_INPUT, |input| microwave_sum(input, None)),
    ("Day 6 - Obscured Airfield, Center Light", AIRFIELD_INPUT, |input| airfield(input, None)),
    ("Day 6 - Obscured Airfield, Light Coordinates", AIRFIELD_INPUT, |input| airfield(input, Some((AIRFIELD_ANCHORS, AIRFIELD_TARGET)))),
    ("Day 7 - Lava Flows, Shovel Coordinates", LAVA_INPUT, |input| lava_location(input, SHOVEL_TARGET)),
    ("Day 7 - Lava Flows, X Coordinates", LAVA_INPUT, |input| lava_location(input, X_TARGET)),
    ("Day 8 - Word Pass, Password", WORD_PASS_INPUT, |input| word_pass(input, 0)),
    ("Day 8 - Word Pass, Password (Offset)", WORD_PASS_INPUT, |input| word_pass(input, WORD_PASS_OFFSET)),
    ("Day 9 - Peaceful Parlor, Trace Print Time", PARLOR_INPUT, |input| parlor_traces(input, false)),
    ("Day 9 - Peaceful Parlor, Trace Print Time (Single Circuit)", PARLOR_INPUT, |input| parlor_traces(input, true)),
    ("Day 10 - Icy Expanse, Robot Instructions", ICY_EXPANSE_INPUT, |input| icy_expanse(input, false)),
    ("Day 10 - Icy Expanse, Robot Instructions (Broadcast)", ICY_EXPANSE_INPUT, |input| icy_expanse(input, true)),
    ("Day 11 - Sprawling Warehouse, Location ID", WAREHOUSE_INPUT, |input| sprawling_warehouse(input, false)),
    ("Day 11 - Sprawling Warehouse, Matching Locations", WAREHOUSE_INPUT, |input| sprawling_warehouse(input, true)),
    ("Day 12 - Unfathomable Workshop, Fewest Steps", WORKSHOP_INPUT, workshop),
];

fn common_ids_product(input: &[u8], most: bool, k: usize) -> Result<Answer, Box<dyn Error>> {
    if k == 0 { return Err("k must be at least 1".into()); }
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for tok in input.split(u8::is_ascii_whitespace).filter(|s| !s.is_empty()) {
        let id = tok.iter().try_fold(0u64, |acc, &b| {
            let d = b.wrapping_sub(b'0');
            if d < 10 { acc.checked_mul(10)?.checked_add(u64::from(d)) } else { None }
        }).ok_or("invalid ID")?;
        *counts.entry(id).or_default() += 1;
    }
    let mut heap = BinaryHeap::with_capacity(k);
    // Keep a size-k min-heap of the best (priority, Reverse(id)) entries: `!n` flips order
    // for least-common, ties favor smaller IDs, and weaker entries are rejected at the root.
    for (id, n) in counts {
        let key = (if most { n } else { !n }, Reverse(id));
        if heap.len() < k {
            heap.push(Reverse(key));
        } else if key > heap.peek().unwrap().0 {
            *heap.peek_mut().unwrap() = Reverse(key);
        }
    }
    if heap.len() < k {
        return Err(format!("expected {k} distinct IDs, found {}", heap.len()).into());
    }
    if heap.iter().any(|&Reverse((_, Reverse(id)))| id == 0) { return Ok(Answer::Num(0)); }
    heap.into_iter()
        .try_fold(1u128, |p, Reverse((_, Reverse(id)))| p.checked_mul(u128::from(id)))
        .map(Answer::Num)
        .ok_or_else(|| "product exceeds u128::MAX".into())
}

fn robot_distance(program: &[u8], longest: bool) -> Result<Answer, Box<dyn Error>> {
    let waypoints = b"roygbv";
    let lap = waypoints.len();
    let program = program.trim_ascii_end();
    let (mut current, mut distance, mut last_offset) = (0, 0, 0);
    for &instruction in program {
        let next = waypoints.iter().position(|&color| color == instruction)
            .ok_or("invalid waypoint: expected r, o, y, g, b, or v")?;
        if longest {
            last_offset = last_offset.max((lap - next) % lap);
        } else {
            distance += ((next + lap - current - 1) % lap + 1) as u128;
            current = next;
        }
    }
    if longest {
        // The backward gaps between greedy moves add up to the final offset from red.
        distance = lap as u128 * program.len() as u128 - last_offset as u128;
    }
    Ok(Answer::Num(distance))
}

fn count_squares(input: &[u8], rotated: bool) -> Result<Answer, Box<dyn Error>> {
    let mut width = None;
    let mut grid = Vec::with_capacity(input.len());
    let (mut trees, mut rows) = (Vec::new(), vec![0]);
    for (y, line) in input.strip_suffix(b"\n").unwrap_or(input).split(|&b| b == b'\n').enumerate() {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if *width.get_or_insert(line.len()) != line.len() {
            return Err("expected a rectangular forest map".into());
        }
        let base = grid.len();
        grid.extend_from_slice(line);
        for (x, &b) in line.iter().enumerate() {
            if b == b'#' { trees.push((x, y, base + x)); }
        }
        rows.push(trees.len());
    }
    let (height, width) = (rows.len() - 1, width.unwrap_or(0));

    let mut squares = 0u64;
    // Use the edge heading right from the topmost corner, breaking ties to the left.
    for (i, &(x, y, a)) in trees[..rows[height.saturating_sub(1)]].iter().enumerate() {
        let max_y = y + if rotated { x.min(height - 2 - y) } else { 0 };
        for &(rx, ry, b) in &trees[i + 1..rows[max_y + 1]] {
            if rx > x && ry + (rx - x) < height {
                let step = (rx - x) * width - (ry - y);
                squares += u64::from((grid[a + step] == b'#') & (grid[b + step] == b'#'));
            }
        }
    }
    Ok(Answer::Num(u128::from(squares)))
}

fn barcode_instructions(input: &[u8], joined: bool) -> Result<Answer, Box<dyn Error>> {
    let shortest = |barcode: &[u8]| {
        (1..barcode.len()).find(|&period| {
            // Readable colors at the same offset in each repeat must agree.
            (0..period.min(barcode.len() - period)).all(|offset| {
                let mut colors = barcode[offset..].iter().step_by(period).filter(|&&color| color != b'?');
                colors.next().is_none_or(|first| colors.all(|color| color == first))
            })
        }).unwrap_or(barcode.len())
    };
    let total = if joined {
        let mut barcode = input.to_vec();
        barcode.retain(|color| !color.is_ascii_whitespace());
        shortest(&barcode)
    } else {
        input.split(u8::is_ascii_whitespace).map(shortest).sum()
    };
    Ok(Answer::Num(total as u128))
}

fn microwave_sum(input: &[u8], max_presses: Option<usize>) -> Result<Answer, Box<dyn Error>> {
    #[derive(Clone, Copy)]
    enum Button<'a> { Append(u128, u128), Mul(u128), Div(u128), Replace(&'a str, &'a str), Oct, Bksp }

    let parse_digits = |s: &str| -> Result<u128, Box<dyn Error>> {
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("invalid number in button: {s}").into());
        }
        Ok(s.parse()?)
    };

    let mut buttons = Vec::new();
    for tok in std::str::from_utf8(input)?.split_whitespace() {
        let inner = tok.strip_prefix('[').and_then(|s| s.strip_suffix(']')).ok_or("invalid button")?;
        let button = if inner == "oct" {
            Button::Oct
        } else if inner == "bksp" {
            Button::Bksp
        } else if let Some(a) = inner.strip_prefix('*') {
            Button::Mul(parse_digits(a)?)
        } else if let Some(a) = inner.strip_prefix('/') {
            let n = parse_digits(a)?;
            if n == 0 { return Err("division by zero button".into()); }
            Button::Div(n)
        } else if let Some((a, b)) = inner.split_once("->") {
            parse_digits(a)?;
            parse_digits(b)?;
            Button::Replace(a, b)
        } else {
            let pow10 = 10u128.checked_pow(inner.len() as u32).ok_or("button value too large")?;
            Button::Append(parse_digits(inner)?, pow10)
        };
        buttons.push(button);
    }

    let mut visited = HashSet::from([0u128]);
    let mut frontier = vec![0u128];
    for _ in 0..max_presses.unwrap_or(usize::MAX) {
        if frontier.is_empty() { break; }
        let mut next = Vec::new();
        for &v in &frontier {
            for &button in &buttons {
                let result = (|| Ok::<_, Box<dyn Error>>(match button {
                    Button::Append(a, pow10) => v.checked_mul(pow10).and_then(|x| x.checked_add(a)).ok_or("overflow")?,
                    Button::Mul(a) => v.checked_mul(a).ok_or("overflow")?,
                    Button::Div(a) => v / a,
                    Button::Replace(a, b) => v.to_string().replace(a, b).parse()?,
                    Button::Oct => format!("{v:o}").parse()?,
                    Button::Bksp => v / 10,
                }))();
                // In unlimited mode, any result over four digits leaves v unchanged.
                if max_presses.is_none() && !matches!(result, Ok(0..=9_999)) { continue; }
                let nv = result?;
                if visited.insert(nv) { next.push(nv); }
            }
        }
        frontier = next;
    }
    visited.into_iter().try_fold(0u128, |sum, v| sum.checked_add(v))
        .map(Answer::Num)
        .ok_or_else(|| "sum exceeds u128::MAX".into())
}

fn airfield(input: &[u8], target: Option<([(i64, i64); 3], usize)>) -> Result<Answer, Box<dyn Error>> {
    let mut adj = Vec::<([usize; 4], usize)>::new();
    for line in std::str::from_utf8(input)?.split_ascii_whitespace() {
        let (a, rest) = line.split_once('-').filter(|(_, r)| !r.is_empty()).ok_or("invalid light connections")?;
        let u: usize = a.parse()?;
        for b in rest.split_terminator(',') {
            let v: usize = b.parse()?;
            if adj.len() <= u.max(v) { adj.resize(u.max(v) + 1, ([0; 4], 0)); }
            for (x, y) in [(u, v), (v, u)] {
                let (ns, d) = &mut adj[x];
                if !ns[..*d].contains(&y) {
                    if *d == 4 { return Err("light has more than 4 wires".into()); }
                    ns[*d] = y; *d += 1;
                }
            }
        }
    }

    let bfs = |start: usize| {
        let (mut dist, mut q, mut i) = (vec![-1i64; adj.len()], Vec::with_capacity(adj.len()), 0);
        dist[start] = 0;
        q.push(start);
        while let Some(&u) = q.get(i) {
            i += 1;
            for &v in &adj[u].0[..adj[u].1] {
                if dist[v] < 0 { dist[v] = dist[u] + 1; q.push(v); }
            }
        }
        dist
    };

    let mut corners = adj.iter().enumerate().filter_map(|(light, &(_, degree))| (degree == 2).then_some(light));
    let first = corners.next().ok_or("expected an airfield corner")?;
    let d1 = bfs(first);
    let second = corners.filter(|&light| d1[light] > 0)
        .min_by_key(|&light| d1[light]).ok_or("expected an adjacent airfield corner")?;
    let (d2, span) = (bfs(second), d1[second]);
    let Some((anchors, goal)) = target else {
        let c = (0..adj.len()).find(|&u| d1[u] == span && d2[u] == span)
            .ok_or("expected a single center light")?;
        return Ok(Answer::Num(c as u128));
    };

    let locate = |u: usize| -> Result<(i64, i64), Box<dyn Error>> {
        let &a = d1.get(u).filter(|&&d| d >= 0).ok_or("light missing from airfield")?;
        // Distances from (0, 0) and (span, 0) are x + y and span - x + y.
        let x = (span + a - d2[u]) / 2;
        Ok((x, a - x))
    };
    let ((bx, by), p2, p3, pt) = (locate(1)?, locate(2)?, locate(3)?, locate(goal)?);
    let apply = |(x, y), (a, b, c, d)| (anchors[0].0 + a * (x - bx) + b * (y - by), anchors[0].1 + c * (x - bx) + d * (y - by));
    [(1, 0, 0, 1), (1, 0, 0, -1), (-1, 0, 0, 1), (-1, 0, 0, -1), (0, 1, 1, 0), (0, 1, -1, 0), (0, -1, 1, 0), (0, -1, -1, 0)]
        .into_iter()
        .find(|&m| apply(p2, m) == anchors[1] && apply(p3, m) == anchors[2])
        .map(|m| { let (x, y) = apply(pt, m); Answer::Coord(x, y) })
        .ok_or_else(|| "no airfield orientation matches the anchor lights".into())
}

fn lava_location(input: &[u8], target: &str) -> Result<Answer, Box<dyn Error>> {
    let pair = |s: &str| -> Result<(f64, f64), Box<dyn Error>> {
        let (x, y) = s.split_once(',').ok_or("invalid coordinates")?;
        Ok((x.parse::<i64>()? as f64, y.parse::<i64>()? as f64))
    };
    let cap = input.len() / 20;
    let (mut ids, mut pivots, mut pool) = (HashMap::with_capacity(cap), Vec::with_capacity(cap), Vec::with_capacity(cap * 4));
    let (mut row, mut next) = (Vec::new(), Vec::new());

    for line in std::str::from_utf8(input)?.lines().filter(|l| !l.trim().is_empty()) {
        let mut it = line.split_ascii_whitespace();
        let mut add = |row: &mut Vec<(usize, f64)>, s, w| {
            let c = if s == target { usize::MAX } else {
                let n = ids.len();
                *ids.entry(s).or_insert_with(|| { pivots.push(None); n })
            };
            if let Some(e) = row.iter_mut().find(|e| e.0 == c) { e.1 += w; } else { row.push((c, w)); }
        };
        row.clear();
        let (mut rx, mut ry) = match [(); 7].map(|_| it.next()) {
            [Some(n), Some("is"), Some("at"), Some(xy), None, ..] => { add(&mut row, n, 1.0); pair(xy)? }
            [Some(n), Some("is"), Some(d), Some("from"), Some(a), None, ..] => { add(&mut row, n, 1.0); add(&mut row, a, -1.0); pair(d)? }
            [Some(n), Some("is"), Some("between"), Some(a), Some("and"), Some(b), None] => { add(&mut row, n, 2.0); add(&mut row, a, -1.0); add(&mut row, b, -1.0); (0.0, 0.0) }
            _ => return Err(format!("invalid location instruction: {line}").into()),
        };
        row.retain(|e| e.1 != 0.0);
        row.sort_unstable_by_key(|e| e.0);

        while let Some(&(c, v)) = row.first() {
            if c == usize::MAX {
                let (x, y) = (rx / v, ry / v);
                if (x - x.round()).abs() > 1e-6 || (y - y.round()).abs() > 1e-6 {
                    return Err(format!("non-integer coordinates for {target}").into());
                }
                return Ok(Answer::Coord(x.round() as i64, y.round() as i64));
            }
            let Some((s, e, px, py)) = pivots[c] else {
                let s = pool.len();
                pool.extend(row[1..].iter().map(|&(k, w)| (k, w / v)));
                pivots[c] = Some((s, pool.len(), rx / v, ry / v));
                break;
            };
            (rx, ry) = (rx - v * px, ry - v * py);
            next.clear();
            let (mut a, mut b) = (&row[1..], &pool[s..e]);
            while let (Some(&(ci, x)), Some(&(cj, y))) = (a.first(), b.first()) {
                let (k, w) = if ci < cj { a = &a[1..]; (ci, x) }
                    else if cj < ci { b = &b[1..]; (cj, -v * y) }
                    else { a = &a[1..]; b = &b[1..]; (ci, x - v * y) };
                if w.abs() > 1e-9 { next.push((k, w)); }
            }
            next.extend_from_slice(a);
            next.extend(b.iter().map(|&(k, y)| (k, -v * y)).filter(|&(_, w)| w.abs() > 1e-9));
            std::mem::swap(&mut row, &mut next);
        }
    }
    Err(format!("could not locate {target}").into())
}

fn word_pass(input: &[u8], offset: u128) -> Result<Answer, Box<dyn Error>> {
    let (mut seed, mut start, mut len) = (None, None, None);
    for line in std::str::from_utf8(input)?.lines().filter(|l| !l.trim().is_empty()) {
        let (k, v) = line.split_once(':').ok_or("invalid word pass parameter")?;
        match k.trim() {
            "Seed" => seed = Some(v.trim().as_bytes()),
            "Password start" => start = Some(v.trim().parse::<u128>()?),
            "Password length" => len = Some(v.trim().parse::<usize>()?),
            _ => return Err(format!("unknown parameter: {k}").into()),
        }
    }
    let (seed, start, len) = (seed.ok_or("missing Seed")?, start.ok_or("missing Password start")?, len.ok_or("missing Password length")?);
    if seed.len() < 2 || start == 0 { return Err("invalid seed or start".into()); }
    let base = seed.len() as u128;
    let out = (0..len as u128).map(|j| {
        let mut i = start + offset - 1 + j;
        while i >= base {
            let d = i - base;
            let n = (8 * d + 1).isqrt().div_ceil(2);
            i = 2 * n - 2 - (d - n * (n - 1) / 2);
        }
        seed[i as usize] as char
    }).collect();
    Ok(Answer::Text(out))
}

fn parlor_traces(input: &[u8], single_circuit: bool) -> Result<Answer, Box<dyn Error>> {
    const COST: [u8; 16] = [0, 0, 0, 11, 0, 2, 5, 0, 0, 13, 3, 0, 7, 0, 0, 0];
    const INVALID: u8 = u8::MAX;
    const COMPLETE: [u8; 256] = {
        let (mut t, mut s) = ([INVALID; 256], 0);
        while s < 255 {
            let (o, c) = ((s & 15) as u8, (s >> 4) as u8);
            t[s] = if o & c != 0 || o.count_ones() > 2 || c.count_ones() > 2 { INVALID }
                else if o.count_ones() == 2 { o | ((o ^ 15) << 4) }
                else if c.count_ones() == 2 { (c ^ 15) | (c << 4) } else { s as u8 };
            s += 1;
        }
        t
    };
    let (mut edges, mut w) = (Vec::with_capacity(input.len() + 300), 0);
    for row in input.trim_ascii_end().split(|&b| b == b'\n').map(|r| r.strip_suffix(b"\r").unwrap_or(r)) {
        if w == 0 { w = row.len(); edges.resize(w + 1, INVALID); }
        if w == 0 || row.len() != w { return Err("expected a non-empty rectangular mainboard".into()); }
        edges.extend(row.iter().map(|&t| match t {
            b'.' => 0, b'#' => INVALID, b'|' => 10, b'-' => 5,
            b'F' => 9, b'7' => 3, b'L' => 12, b'J' => 6, _ => 0xFE,
        }).chain([INVALID]));
    }
    if edges.contains(&0xFE) { return Err("invalid mainboard tile".into()); }
    let (stride, end, mut paths) = (w + 1, edges.len(), 0);
    edges.resize(end + stride, INVALID);
    for i in stride..end {
        if edges[i] == INVALID { continue; }
        paths += 1;
        edges[i] |= (edges[i] | ((edges[i - stride] & 4) | (edges[i + 1] & 8)) >> 2
            | (((edges[i + stride] & 1) | (edges[i - 1] & 2)) << 2)) << 4;
    }
    for e in &mut edges[stride..end] { if *e != INVALID { *e &= 0xF0; } }
    if paths == 0 { return Err("mainboard has no traces".into()); }
    fn solve(
        mut edges: Vec<u8>, mut ends: Vec<u32>, mut paths: usize,
        mut pending: Vec<(usize, u8)>, mut scan: std::ops::Range<usize>, stride: usize, single_circuit: bool,
    ) -> Option<Vec<u8>> {
        let offsets = [stride.wrapping_neg(), 1, stride, usize::MAX];
        while let Some((i, add)) = pending.pop().or_else(|| scan.by_ref().rev().find(|&i| COMPLETE[edges[i] as usize] != edges[i]).map(|i| (i, 0))) {
            let next = COMPLETE[(edges[i] | add) as usize];
            if next == INVALID { return None; }
            let mut changes = next ^ edges[i];
            edges[i] = next;
            while changes != 0 {
                let dir = changes.trailing_zeros();
                changes ^= 1 << dir;
                let j = i.wrapping_add(offsets[(dir & 3) as usize]);
                edges[j] |= 1u8 << (dir ^ 2);
                let nj = COMPLETE[edges[j] as usize];
                if nj == INVALID { return None; }
                if nj != edges[j] && j >= scan.end { pending.push((j, 0)); }
                if !single_circuit || dir >= 4 { continue; }
                let (a, b) = (ends[i] as usize, ends[j] as usize);
                paths -= 1;
                if a == j { if paths != 0 { return None; } continue; }
                (ends[a], ends[b]) = (b as u32, a as u32);
                if paths > 1 {
                    let (lo, hi) = (a.min(b), a.max(b));
                    let close = if hi - lo == 1 { 0x20 } else if hi - lo == stride { 0x40 } else { 0 };
                    if close != 0 && edges[lo] & (close | close >> 4) == 0 { pending.push((lo, close)); }
                }
            }
        }
        if !single_circuit || paths == 0 { return Some(edges); }
        let i = edges.iter().position(|&s| (s | s.rotate_left(4)) != INVALID)?;
        let bit = 1u8 << (15 & !(edges[i] | (edges[i] >> 4))).trailing_zeros();
        solve(edges.clone(), ends.clone(), paths, vec![(i, bit)], 0..0, stride, true)
            .or_else(|| solve(edges, ends, paths, vec![(i, bit << 4)], 0..0, stride, true))
    }
    let ends = if single_circuit { (0..(end + stride) as u32).collect() } else { Vec::new() };
    let edges = solve(edges, ends, paths, Vec::new(), stride..end, stride, single_circuit)
        .ok_or("mainboard has no valid trace layout")?;
    Ok(Answer::Num(edges[stride..end].chunks_exact(stride).enumerate().flat_map(|(r, row)| {
        row.iter().enumerate().map(move |(c, &t)| u128::from(COST[(t & 15) as usize]) * (1 + r as u128 + 1000 * c as u128))
    }).sum()))
}

fn icy_expanse(input: &[u8], broadcast: bool) -> Result<Answer, Box<dyn Error>> {
    let (text, mut product) = (std::str::from_utf8(input)?.replace('\r', ""), None::<u128>);
    for block in text.split("\n\n").map(|s| s.trim_matches('\n')).filter(|s| !s.trim().is_empty()) {
        let (w, n) = (block.lines().next().unwrap().len() + 1, block.matches('@').count());
        if block.lines().any(|r| r.len()+1 != w) { return Err("expected a rectangular region".into()); }
        let (pad, neighbors) = (vec![b'#'; w+1], |u: usize| [u-w, u+1, u+w, u-1]);
        let (grid, shared) = ([&pad[1..], block.as_bytes(), &pad].concat(), broadcast && n > 1);
        if grid.iter().any(|b| !b"#.@S\n".contains(b)) { return Err("invalid icy expanse tile".into()); }
        if n != block.matches('S').count() { return Err("robot cannot reach a shelter".into()); }
        let (mut id, mut mazes, mut tree, mut sum) = (vec![usize::MAX; grid.len()], Vec::new(), true, 0u128);
        'shelters: for root in block.match_indices('S').map(|(i,_)| i+w) {
            if std::mem::replace(&mut id[root], 0) != usize::MAX { return Err("multiple shelters in a maze".into()); }
            let (mut queue, mut start, mut k) = (Vec::with_capacity(128), None, 0);
            queue.push((root, 0u32, 0, 0u8));
            while let Some(&(cell, dist, parent, _)) = queue.get(k) {
                if grid[cell] == b'@' { if !shared { sum += dist as u128; continue 'shelters; } start = Some(k); }
                for (dir, v) in neighbors(cell).into_iter().enumerate().filter(|&(_,v)| !matches!(grid[v], b'#' | b'\n')) {
                    if id[v] == usize::MAX { id[v] = queue.len(); queue.push((v, dist+1, k, dir as u8)); }
                    else if id[v] != parent { tree = false; }
                }
                k += 1;
            }
            let start = start.ok_or("robot cannot reach a shelter")?;
            let (mut index, mut nodes, mut moves) = (vec![0; queue.len()], Vec::new(), Vec::with_capacity(queue.len()));
            for u in std::iter::successors(Some(start), |&u| (u != 0).then_some(queue[u].2)) { index[u] = 1; }
            for (u, &(cell, dist, parent, dir)) in queue.iter().enumerate() {
                if index[u] != 0 || queue.len() <= 128 { index[u] = nodes.len(); nodes.push((dist, index[parent], dir)); }
                else { index[u] = index[parent]; }
                moves.push(neighbors(cell).map(|v| if id[v] == usize::MAX { u } else { id[v] }));
            }
            mazes.push((start, moves, nodes, index));
        }
        if let Some(bits) = mazes.iter().map(|(_, moves, ..)| (moves.len()-1).ilog2() as usize + 1).max() {
            if bits*n > usize::BITS as usize { return Err("region state too large".into()); }
            let at = |s: usize, i: usize| (s >> (i*bits)) & ((1<<bits)-1);
            let (start, mut pairs) = ((0..n).fold(0, |s,i| s | (mazes[i].0 << (i*bits))), Vec::new());
            for i in (0..n).filter(|_| tree) { for j in 0..i {
                let ((_, _, a, left), (_, _, b, right)) = (&mazes[i], &mazes[j]);
                let mut table = vec![0u32; a.len()*b.len()];
                for (u, &(du,p,x)) in a.iter().enumerate() {
                    let (row, prev) = (u*b.len(), p*b.len());
                    for (v, &(dv,q,y)) in b.iter().enumerate() {
                        table[row+v] = if u == 0 || v == 0 { du+dv }
                            else if x == y { 1+table[prev+q] } else { 1+table[prev+v].min(table[row+q]) };
                    }
                }
                pairs.push(move |s| table[left[at(s,i)]*b.len()+right[at(s,j)]] as usize);
            } }
            pairs.sort_unstable_by_key(|h| Reverse(h(start)));
            let mut dense = vec![0u32; if n == 2 && bits <= 11 { mazes[1].1.len() << bits } else { 0 }];
            let (mut best, mut buckets, mut f) = (HashMap::with_capacity(4096), vec![vec![(0u32, start)]], 0);
            sum = loop {
                let Some((g, state)) = buckets.get_mut(f).ok_or("no broadcast solution")?.pop() else { f+=1; continue };
                if state == 0 { break g.into(); }
                for next in mazes.iter().enumerate().fold([0; 4], |moves, (i, (_, steps, ..))| {
                    std::array::from_fn(|d| moves[d] | (steps[at(state,i)][d] << (i*bits)))
                }) {
                    let seen = dense.get_mut(next).unwrap_or_else(|| best.entry(next).or_default());
                    if next == state || (*seen != 0 && *seen <= g+1) { continue; }
                    *seen = g+1;
                    let rank = (g+1) as usize + pairs.iter().take(16).map(|h| h(next)).max().unwrap_or(0);
                    if rank >= buckets.len() { buckets.resize_with(rank+1, Vec::new); }
                    buckets[rank].push((g+1, next));
                }
            };
        }
        product = Some(product.unwrap_or(1).checked_mul(sum).ok_or("product exceeds u128::MAX")?);
    }
    Ok(Answer::Num(product.ok_or("expected at least one region")?))
}

fn sprawling_warehouse(mut src: &[u8], reverse: bool) -> Result<Answer, Box<dyn Error>> {
    let (mut acc, mut sign, mut ops) = (2026i64, 1i64, Vec::with_capacity(if reverse { src.len()/24 } else { 0 }));
    let number = |s: &mut &[u8], skip: usize| {
        let (neg, mut n) = (s[skip] == b'-', 0i64);
        *s = &s[skip + neg as usize..];
        while let [d @ b'0'..=b'9', rest @ ..] = *s { n = n*10 + (d-b'0') as i64; *s = rest; }
        if neg { -n } else { n }
    };
    while !src.is_empty() { // Fold unconditional steps into acc + sign*t in reverse mode.
        let (m, value) = if src[6] == b'a' { (1, acc + number(&mut src, 12)) }
            else { let x = number(&mut src, 6); src = &src[6..]; (-1, x-acc) };
        if src.starts_with(b" ") {
            let lt = (src[8] == b'<') ^ (sign < 0);
            let cut = sign*(number(&mut src, 10)-acc) + i64::from(!lt);
            if reverse { ops.push((lt, cut, m, sign*(value-acc)+i64::from(m<0), 0, (0,0,0,0))); }
            else if (0 < cut) == lt { acc = value; }
        } else { acc = value; if reverse { sign *= m; } }
        src = src.trim_ascii_start();
    }
    if !reverse { return Ok(if acc < 0 { Answer::Text(acc.to_string()) } else { Answer::Num(acc as u128) }); }
    let target = sign*(2026-acc);
    let mut bounds = (target, target+1, 0, 1);
    // Prefix differences count matching IDs. Offset d joins the two branches at each cut.
    for i in (0..ops.len()).rev() {
        let ((lt, cut, m, b, ..), (lo, hi, l, r)) = (ops[i], bounds);
        let prefix = |mut t: i64| {
            let (mut n, mut s) = (0, 1);
            for &(lt, cut, m, b, d, (lo, hi, l, r)) in &ops[i+1..] {
                if t <= lo || t >= hi || hi-lo == r-l { return n+s*(l+t-lo).max(l).min(r); }
                if (t < cut) == lt { n += s*d; s *= m; t = m*t+b; }
            }
            n + s*i64::from(t > target)
        };
        let d = prefix(cut) - m*prefix(m*cut+b);
        let (u, v, p, q) = if m>0 { (lo-b, hi-b, l+d, r+d) } else { (b-hi, b-lo, d-r, d-l) };
        bounds = if lt { (u.min(lo.max(cut)), hi.max(cut), p, r) } else { (lo.min(cut), v.max(hi.min(cut)), l, q) };
        ops[i] = (lt, cut, m, b, d, bounds);
    }
    Ok(Answer::Num((bounds.3 - bounds.2) as u128))
}

fn workshop(input: &[u8]) -> Result<Answer, Box<dyn Error>> {
    let n = input[11..].iter().position(|&b| b == b'\n').unwrap();
    let (w, size, h) = (n+1, n*(n+1), n/2);
    let doors = [w+h, w*(h+1)+n-1, size+h, w*(h+1)]; // North, east, south, west
    let (mut grid, mut path, mut stack) = (vec![0; size+2*w], vec![0; size], Vec::with_capacity(size));
    let (mut cost, mut routes) = ([0u64; 128*16], Vec::new());
    // Each connected door pair has one route. Measure floor paths first, then trace room templates.
    for (floor, room) in [true,false].into_iter().flat_map(|f| input.chunks(2*size+14).map(move |r| (f,r))) {
        let (id, at) = (16*room[6] as usize, 11 + usize::from(floor)*(size+1));
        grid[w..w+size-1].copy_from_slice(&room[at..at+size-1]);
        for start in 0..3 {
            let mut left = if floor { 3-start } else { (start+1..4).filter(|d| cost[id+4*start+d] > 0).count() };
            if left == 0 { continue; }
            stack.push((doors[start], start, 0, 0));
            while let Some((u, from, depth, key)) = stack.pop() {
                path[depth] = key;
                let base = 16*grid[u] as usize + 4*from;
                for (d,v) in [u-w,u+1,u+w,u-1].into_iter().enumerate() {
                    if d == from || (!floor && cost[base+d] == 0) { continue; }
                    if grid[v] >= b'.' { stack.push((v,d^2,depth+1,base+d)); }
                    else if d > start && u == doors[d] {
                        let (a,b) = (id+4*start+d, id+4*d+start);
                        if floor { cost[a] = (depth+1) as u64; cost[b] = cost[a]; }
                        else { path[depth+1] = base+d; routes.push((a,b,path[1..=depth+1].to_vec())); }
                        left -= 1; if left == 0 { stack.clear(); break; }
                    }
                }
            }
        }
    }
    for _ in 0..9 { // Initial T deployment and eight expansions, counting both endpoint tiles.
        let prev = cost;
        for &(a,b,ref route) in &routes { cost[a] = route.iter().map(|&i| prev[i]).sum(); cost[b] = cost[a]; }
    }
    Ok(Answer::Num((cost[16*b'T' as usize + 4*3+1]-1) as u128))
}

fn main() -> Result<(), Box<dyn Error>> {
    if std::env::args_os().len() > 1 {
        return Err("this program takes no command-line arguments".into());
    }
 //   if !io::stdin().is_terminal() {
 //       let mut input = Vec::new();
 //       io::stdin().lock().read_to_end(&mut input)?;
 //       println!("{}", common_ids_product(&input, true, MOST_COMMON_COUNT)?);
 //       return Ok(());
 //   }

    let labels = OPTIONS.iter().map(|(label, ..)| label);
    let menu = Select::new().with_prompt("Use ↑/↓ and Enter").items(labels).default(0);
    if let Some(selected) = menu.interact_opt()? {
        let (_, file, solve) = OPTIONS[selected];
        println!("{}", solve(&std::fs::read(file)?)?);
    }
    Ok(())
}
