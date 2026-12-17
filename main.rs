use dialoguer::Select;
use std::{cmp::Reverse, collections::{HashMap, HashSet, VecDeque}, error::Error, fmt};

enum Answer { Num(i128), Coord(i64, i64), Text(String) }

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Num(n) => write!(f, "{n}"),
            Self::Coord(x, y) => write!(f, "{x},{y}"),
            Self::Text(s) => f.write_str(s),
        }
    }
}

type Solver = fn(&[u8], bool) -> Result<Answer, Box<dyn Error>>;
const DAYS: &[(&str, &[&str], Solver)] = &[
    ("Dusty Shed", &["Most common", "Least common"], |i,p| common_ids_product(i, !p, 3)),
    ("Fulminating Farmland", &["Current Waypoints", "Longest Waypoints"], robot_distance),
    ("Foggy Forest", &["Squares", "Squares (Rotated)"], count_squares),
    ("Perilous Pier", &["Printer Instructions", "Printer Instructions (Giant Barcode)"], barcode_instructions),
    ("Rhythmic Factory", &["Reachable Sum", "Reachable Sum (Unlimited)"], |i,p| microwave_sum(i, (!p).then_some(3))),
    ("Obscured Airfield", &["Center Light", "Light Coordinates"], |i,p| airfield(i, p.then_some(([(47,30),(29,59),(56,35)], 2026)))),
    ("Lava Flows", &["Shovel Coordinates", "X Coordinates"], |i,p| lava_location(i, if p { "X" } else { "SHOVEL" })),
    ("Word Pass", &["Password", "Password (Offset)"], |i,p| word_pass(i, if p { 100_000_000_000_000 } else { 0 })),
    ("Peaceful Parlor", &["Trace Print Time", "Trace Print Time (Single Circuit)"], parlor_traces),
    ("Icy Expanse", &["Robot Instructions", "Robot Instructions (Broadcast)"], icy_expanse),
    ("Sprawling Warehouse", &["Location ID", "Matching Locations"], sprawling_warehouse),
    ("Unfathomable Workshop", &["Fewest Steps"], |i,_| workshop(i)),
];

fn options() -> impl Iterator<Item = (usize, String, Solver, bool)> {
    DAYS.iter().enumerate().flat_map(|(i, &(name, parts, solve))| parts.iter().enumerate()
        .map(move |(p, part)| (i+1, format!("Day {} - {name}, {part}", i+1), solve, p==1)))
}

fn padded_grid(src: &[u8], pad: u8, map: impl Fn(u8) -> u8) -> Result<(Vec<u8>, usize, usize), Box<dyn Error>> {
    let rows = src.trim_ascii_end().split(|&b| b == b'\n').map(|r| r.strip_suffix(b"\r").unwrap_or(r));
    let stride = rows.clone().next().unwrap().len()+1;
    let mut grid = Vec::with_capacity(src.len() + 2*stride + 1);
    grid.resize(stride, pad);
    for row in rows {
        if row.len()+1 != stride || stride == 1 { return Err("invalid grid dimensions".into()); }
        grid.extend(row.iter().copied().map(&map).chain([pad]));
    }
    let end = grid.len();
    grid.resize(end + stride, pad);
    Ok((grid, stride, end))
}

fn common_ids_product(input: &[u8], most: bool, k: usize) -> Result<Answer, Box<dyn Error>> {
    let (mut counts, mut extra) = ([0usize; 1000], HashMap::new());
    for tok in std::str::from_utf8(input)?.split_ascii_whitespace() {
        let id = tok.parse::<u64>()?;
        if id < 1000 { counts[id as usize] += 1; } else { *extra.entry(id).or_default() += 1; }
    }
    let mut items: Vec<_> = (0u64..).zip(counts).filter(|&(_, n)| n != 0).chain(extra).collect();
    if k == 0 || items.len() < k { return Err("invalid number of IDs requested".into()); }
    items.select_nth_unstable_by_key(k - 1, |&(id, n)| (if most { !n } else { n }, id));
    if items[..k].iter().any(|&(id, _)| id == 0) { return Ok(Answer::Num(0)); }
    items[..k].iter().try_fold(1i128, |p, &(id, _)| p.checked_mul(i128::from(id)))
        .map(Answer::Num).ok_or_else(|| "product exceeds i128::MAX".into())
}

fn robot_distance(program: &[u8], longest: bool) -> Result<Answer, Box<dyn Error>> {
    let (waypoints, program) = (b"roygbv", program.trim_ascii_end());
    let (lap, mut current, mut distance, mut last_offset) = (waypoints.len(), 0, 0i128, 0);
    for &instruction in program {
        let next = waypoints.iter().position(|&c| c == instruction).ok_or("invalid waypoint")?;
        if longest { last_offset = last_offset.max((lap - next) % lap); }
        else { distance += ((next + lap - current - 1) % lap + 1) as i128; current = next; }
    }
    Ok(Answer::Num(if longest { (lap * program.len() - last_offset) as i128 } else { distance }))
}

fn count_squares(input: &[u8], rotated: bool) -> Result<Answer, Box<dyn Error>> {
    let (grid, stride, end) = padded_grid(input, 0, |b| b)?;
    let (mut trees, mut rows) = (Vec::with_capacity(input.len()/16), vec![0]);
    for (y, row) in grid[stride..end].chunks_exact(stride).enumerate() {
        for (x,&b) in row.iter().enumerate() { if b == b'#' { trees.push((x, y, (y+1)*stride+x)); } }
        rows.push(trees.len());
    }
    let (height, mut squares) = (rows.len() - 1, 0usize);
    // Use the edge heading right from the topmost corner, breaking ties to the left.
    for (i, &(x, y, a)) in trees[..rows[height.saturating_sub(1)]].iter().enumerate() {
        let max_y = y + if rotated { x.min(height - 2 - y) } else { 0 };
        for &(rx, ry, b) in &trees[i + 1..rows[max_y + 1]] {
            if rx > x && ry + (rx - x) < height {
                let step = (rx - x) * stride - (ry - y);
                squares += usize::from((grid[a + step] == b'#') & (grid[b + step] == b'#'));
            }
        }
    }
    Ok(Answer::Num(squares as i128))
}

fn barcode_instructions(input: &[u8], joined: bool) -> Result<Answer, Box<dyn Error>> {
    let shortest = |barcode: &[u8]| (1..barcode.len()).find(|&period| {
        // Readable colors at the same offset in each repeat must agree.
        (0..period.min(barcode.len() - period)).all(|offset| {
            let mut colors = barcode[offset..].iter().step_by(period).filter(|&&color| color != b'?');
            colors.next().is_none_or(|first| colors.all(|color| color == first))
        })
    }).unwrap_or(barcode.len());
    let total = if joined {
        let mut barcode = input.to_vec();
        barcode.retain(|b| !b.is_ascii_whitespace());
        shortest(&barcode)
    } else { input.split(u8::is_ascii_whitespace).map(shortest).sum() };
    Ok(Answer::Num(total as i128))
}

fn microwave_sum(input: &[u8], max_presses: Option<usize>) -> Result<Answer, Box<dyn Error>> {
    enum Btn<'a> { Append(u128, u128), Mul(u128), Div(u128), Rep(&'a str, &'a str), Oct }
    let num = str::parse::<u128>;
    let buttons = std::str::from_utf8(input)?.split_ascii_whitespace().map(|tok| {
        let s = &tok[1..tok.len()-1];
        Ok::<_, Box<dyn Error>>(match s {
            "oct" => Btn::Oct, "bksp" => Btn::Div(10),
            _ if let Some(a) = s.strip_prefix('*') => Btn::Mul(num(a)?),
            _ if let Some(a) = s.strip_prefix('/') => Btn::Div(a.parse::<std::num::NonZeroU128>()?.get()),
            _ if let Some((a,b)) = s.split_once("->") => Btn::Rep(a,b),
            _ => Btn::Append(num(s)?, 10u128.checked_pow(s.len() as u32).ok_or("button too large")?),
        })
    }).collect::<Result<Vec<_>, _>>()?;
    let (mut seen, mut large, mut sum) = ([false; 10_000], HashSet::new(), 0i128);
    let mut queue = VecDeque::from([(0u128, 0)]);
    seen[0] = true;
    while let Some((v, depth)) = queue.pop_front() {
        if Some(depth) == max_presses { break; }
        for button in &buttons {
            let x = match *button {
                Btn::Append(a,p) => v.checked_mul(p).and_then(|x| x.checked_add(a)),
                Btn::Mul(a) => v.checked_mul(a), Btn::Div(a) => Some(v / a),
                Btn::Rep(a,b) => num(&v.to_string().replace(a,b)).ok(),
                Btn::Oct => num(&format!("{v:o}")).ok(),
            };
            if max_presses.is_none() && !matches!(x, Some(0..=9999)) { continue; }
            let x = x.ok_or("button overflow")?;
            let new = if x < 10_000 { !std::mem::replace(&mut seen[x as usize], true) } else { large.insert(x) };
            if new { queue.push_back((x,depth+1)); sum = sum.checked_add(x.try_into()?).ok_or("sum overflow")?; }
        }
    }
    Ok(Answer::Num(sum))
}

fn airfield(input: &[u8], target: Option<([(i64, i64); 3], usize)>) -> Result<Answer, Box<dyn Error>> {
    let (mut adj, mut root, mut n) = (Vec::with_capacity(input.len()/10), None, 0usize);
    for b in input.iter().copied().chain(*b"\n") {
        if b.is_ascii_digit() { n = n*10 + (b-b'0') as usize; continue; }
        if b == b'\r' { continue; }
        if b == b'-' { root = Some(n); } else if let Some(u) = root {
            if adj.len() <= u.max(n) { adj.resize(u.max(n)+1, ([0usize;4], 0usize)); }
            for (a,b) in [(u,n),(n,u)] {
                let (ns, d) = &mut adj[a];
                if !ns[..*d].contains(&b) { ns[*d] = b; *d += 1; }
            }
            if b == b'\n' { root = None; }
        }
        n = 0;
    }
    let mut q = VecDeque::with_capacity(adj.len());
    let mut bfs = |start: usize| {
        let mut dist = vec![-1i64; adj.len()];
        q.push_back(start); dist[start] = 0;
        while let Some(u) = q.pop_front() {
            for &v in &adj[u].0[..adj[u].1] { if dist[v] < 0 { dist[v] = dist[u] + 1; q.push_back(v); } }
        }
        dist
    };
    let mut corners = adj.iter().enumerate().filter_map(|(i, &(_, d))| (d == 2).then_some(i));
    let d1 = bfs(corners.next().ok_or("missing corner")?);
    let second = corners.min_by_key(|&u| d1[u]).ok_or("missing second corner")?;
    let (d2, span) = (bfs(second), d1[second]);
    let Some((anchors, goal)) = target else {
        return Ok(Answer::Num((0..adj.len()).find(|&u| d1[u] == span && d2[u] == span).ok_or("no center")? as i128));
    };
    let locate = |u: usize| { let x = (span + d1[u] - d2[u])/2; (x, d1[u]-x) };
    let [(bx, by), p2, p3, pt] = [1,2,3,goal].map(locate);
    let apply = |(x, y), (a, b, c, d)| (anchors[0].0 + a * (x - bx) + b * (y - by), anchors[0].1 + c * (x - bx) + d * (y - by));
    [(1, 0, 0, 1), (1, 0, 0, -1), (-1, 0, 0, 1), (-1, 0, 0, -1), (0, 1, 1, 0), (0, 1, -1, 0), (0, -1, 1, 0), (0, -1, -1, 0)]
        .into_iter().find(|&m| apply(p2, m) == anchors[1] && apply(p3, m) == anchors[2])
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
    let mut fields = std::str::from_utf8(input)?.lines().filter_map(|s| s.split_once(':').map(|(_, v)| v.trim()));
    let [Some(seed), Some(start), Some(len)] = [(); 3].map(|_| fields.next()) else { return Err("missing field".into()) };
    let (base, start, len) = (seed.len() as u128, start.parse::<u128>()?, len.parse::<u128>()?);
    if base < 2 || start == 0 { return Err("invalid seed or start".into()); }
    Ok(Answer::Text((0..len).map(|j| {
        let mut i = start + offset - 1 + j;
        while let Some(d) = i.checked_sub(base) {
            let n = (8 * d + 1).isqrt().div_ceil(2);
            i = 2 * n - 2 - (d - n * (n - 1) / 2);
        }
        seed.as_bytes()[i as usize] as char
    }).collect()))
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
    let (mut edges, stride, end) = padded_grid(input, INVALID, |t| match t {
        b'.' => 0, b'#' => INVALID, b'|' => 10, b'-' => 5,
        b'F' => 9, b'7' => 3, b'L' => 12, b'J' => 6, _ => 0xFE,
    })?;
    let mut paths = 0;
    for i in stride..end {
        match edges[i] { INVALID => continue, 0xFE => return Err("invalid mainboard tile".into()), _ => () }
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
        row.iter().enumerate().map(move |(c, &t)| i128::from(COST[(t & 15) as usize]) * (1 + r as i128 + 1000 * c as i128))
    }).sum()))
}

fn icy_expanse(input: &[u8], broadcast: bool) -> Result<Answer, Box<dyn Error>> {
    let (text, mut product) = (std::str::from_utf8(input)?, None::<i128>);
    for block in text.split(if text.contains('\r') { "\r\n\r\n" } else { "\n\n" }).map(str::trim).filter(|s| !s.is_empty()) {
        let (grid, w, end) = padded_grid(block.as_bytes(), b'#', |b| b)?;
        let (n, neighbors) = (grid[w..end].iter().filter(|&&b| b == b'@').count(), |u: usize| [u - w, u + 1, u + w, u - 1]);
        let shared = broadcast && n > 1;
        if n != grid[w..end].iter().filter(|&&b| b == b'S').count() { return Err("robot cannot reach a shelter".into()); }
        let (mut id, mut mazes, mut tree, mut sum) = (vec![usize::MAX; grid.len()], Vec::new(), true, 0i128);
        'shelters: for root in (w..end).filter(|&i| !matches!(grid[i], b'#' | b'.' | b'@')) {
            if grid[root] != b'S' { return Err("invalid maze tile".into()); }
            if std::mem::replace(&mut id[root], 0) != usize::MAX { return Err("multiple shelters in a maze".into()); }
            let (mut queue, mut start, mut k) = (Vec::with_capacity(128), None, 0);
            queue.push((root, 0u32, 0, 0u8));
            while let Some(&(cell, dist, parent, _)) = queue.get(k) {
                if grid[cell] == b'@' { if !shared { sum += dist as i128; continue 'shelters; } start = Some(k); }
                for (dir, v) in neighbors(cell).into_iter().enumerate().filter(|&(_, v)| grid[v] != b'#') {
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
            let mut best = HashMap::with_capacity(if dense.is_empty() { 4096 } else { 0 });
            let (mut buckets, mut f) = (vec![vec![(0u32, start)]], 0);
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
        product = Some(product.unwrap_or(1).checked_mul(sum).ok_or("product exceeds i128::MAX")?);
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
    if !reverse { return Ok(Answer::Num(acc.into())); }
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
    Ok(Answer::Num((bounds.3 - bounds.2) as i128))
}

fn workshop(input: &[u8]) -> Result<Answer, Box<dyn Error>> {
    if input.contains(&b'\r') { return workshop(&input.iter().copied().filter(|&b| b != b'\r').collect::<Vec<_>>()); }
    let n = input[11..].iter().position(|&b| b == b'\n').unwrap();
    let (w, size, h) = (n+1, n*(n+1), n/2);
    let doors = [w+h, w*(h+1)+n-1, size+h, w*(h+1)]; // North, east, south, west
    let (mut grid, mut path, mut stack) = (vec![0; size+2*w], vec![0; size+2*w], Vec::with_capacity(size));
    let (mut cost, mut routes) = ([0u64; 128*16], Vec::new());
    // Relax floor distances, then trace the unique routes through each template.
    for (floor, room) in [true,false].into_iter().flat_map(|f| input.chunks(2*size+14).map(move |r| (f,r))) {
        let (id, at) = (16*room[6] as usize, 11 + usize::from(floor)*(size+1));
        grid[w..w+size-1].copy_from_slice(&room[at..at+size-1]);
        for start in 0..3 {
            let mut left = if floor { 3-start } else { (start+1..4).filter(|d| cost[id+4*start+d] > 0).count() };
            if left == 0 { continue; }
            if floor { path.fill(usize::MAX); }
            stack.push((doors[start], start, 0, 0));
            while let Some((u, from, depth, key)) = stack.pop() {
                if floor { if depth >= path[u] { continue; } path[u] = depth; }
                else { path[depth] = key; }
                let base = 16*grid[u] as usize + 4*from;
                for (d,v) in [u-w,u+1,u+w,u-1].into_iter().enumerate() {
                    if d == from || (!floor && cost[base+d] == 0) { continue; }
                    if grid[v] >= b'.' { stack.push((v,d^2,depth+1,base+d)); }
                    else if d > start && u == doors[d] {
                        let (a,b) = (id+4*start+d, id+4*d+start);
                        if floor { cost[a] = (depth+1) as u64; cost[b] = cost[a]; continue; }
                        path[depth+1] = base+d; routes.push((a,b,path[1..=depth+1].to_vec()));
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
    Ok(Answer::Num((cost[16*b'T' as usize + 4*3+1]-1) as i128))
}

fn read_input(day: usize) -> std::io::Result<Vec<u8>> {
    std::fs::read(format!("inputs/input{day}.txt"))
}

fn main() -> Result<(), Box<dyn Error>> {
    if std::env::args_os().len() > 1 { return Err("this program takes no command-line arguments".into()); }
    let menu: Vec<_> = options().collect();
    let labels = menu.iter().map(|(_, label, ..)| label);
    if let Some(selected) = Select::new().with_prompt("Use ↑/↓ and Enter").items(labels).default(0).interact_opt()? {
        let (day, _, solve, part2) = menu[selected];
        println!("{}", solve(&read_input(day)?, part2)?);
    }
    Ok(())
}
