//! Synthetic tile-map workload for profiling dijkstra-suite with
//! `cargo flamegraph` and `dhat`.
//!
//! Lives in the separate `dijkstra-suite-profile` crate (see tools/profile/Cargo.toml)
//! so that `dhat` never appears as a dependency of the `dijkstra-suite` library itself.
//!
//! Usage (run from tools/profile, or from the workspace root with -p):
//!   cargo run --release --bin profile_run
//!   cargo run --release --bin profile_run -- lg
//!   cargo run --release --bin profile_run -- 37 22
//!   cargo run --release --features dhat-heap --bin profile_run -- xl
//!   cargo flamegraph --bin profile_run -- 2xl
//!
//! Map size can be overridden on the command line — the `--` before the
//! arguments is required so cargo forwards them to the binary instead of
//! trying to parse them itself:
//!   <no args>          use the MAP_SIZE constant below
//!   <preset>            one of xs, sm, md, lg, xl, 2xl, 3xl (case-insensitive)
//!   <width> <height>    custom dimensions, e.g. `-- 37 22`
//! An unrecognized preset or unparseable custom size prints a warning and
//! falls back to MAP_SIZE rather than aborting the run.
//!
//! Builds a tile-map graph with (i32, i32) node ids and f32 edge weights,
//! wiring edges via the real, public csv::load::update::update_neighbour —
//! so orthogonal (1.0) vs diagonal (2.1) weight assignment is the actual
//! library logic, not a duplicated copy of it. A fraction of tiles are
//! marked non-walkable (holes), mirroring PositionKind::NotWalkable
//! ("x"/"X" cells), and simply get no node inserted, same as the CSV
//! loader's `continue` on those cells.
//!
//! This isolates the algorithm's hot path from CSV/disk I/O — for profiling
//! the parsing path itself, point flamegraph/dhat at csv::load::LoadCSV
//! against a large generated CSV file instead.

use dijkstra_suite::csv::load::update::{Neighbour, update_neighbour};
use dijkstra_suite::dijkstra::dijkstra_path;
use dijkstra_suite::graph::Graph;
use dijkstra_suite::node::Node;
use std::io::Write;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

/// Preset map sizes. Change MAP_SIZE below to switch what profile_run generates.
#[derive(Debug, Clone, Copy)]
enum MapSize {
    Xs,               // 3x3
    Sm,               // 5x5
    Md,               // 7x7
    Lg,               // 10x10
    Xl,               // 50x50
    Xxl,              // 100x100 ("2XL")
    Xxxl,             // 200x200 ("3XL")
    Custom(i32, i32), // arbitrary width x height
}

impl MapSize {
    const fn dimensions(self) -> (i32, i32) {
        match self {
            MapSize::Xs => (3, 3),
            MapSize::Sm => (5, 5),
            MapSize::Md => (7, 7),
            MapSize::Lg => (10, 10),
            MapSize::Xl => (50, 50),
            MapSize::Xxl => (100, 100),
            MapSize::Xxxl => (200, 200),
            MapSize::Custom(w, h) => (w, h),
        }
    }

    const fn label(self) -> &'static str {
        match self {
            MapSize::Xs => "XS",
            MapSize::Sm => "SM",
            MapSize::Md => "MD",
            MapSize::Lg => "LG",
            MapSize::Xl => "XL",
            MapSize::Xxl => "2XL",
            MapSize::Xxxl => "3XL",
            MapSize::Custom(_, _) => "Custom",
        }
    }
}

impl std::fmt::Display for MapSize {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (w, h) = self.dimensions();
        write!(f, "{} ({w}x{h})", self.label())
    }
}

/// Pick the default generated map size (used when no CLI args are given).
const MAP_SIZE: MapSize = MapSize::Sm;

/// Parses map size from CLI args, falling back to MAP_SIZE with a warning
/// on anything unrecognized. See the usage note in the module doc comment.
fn parse_map_size_from_args() -> MapSize {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => MAP_SIZE,
        [preset] => match preset.to_uppercase().as_str() {
            "XS" => MapSize::Xs,
            "SM" => MapSize::Sm,
            "MD" => MapSize::Md,
            "LG" => MapSize::Lg,
            "XL" => MapSize::Xl,
            "2XL" | "XXL" => MapSize::Xxl,
            "3XL" | "XXXL" => MapSize::Xxxl,
            other => {
                eprintln!(
                    "Unrecognized map size preset '{other}' — valid presets are XS, SM, MD, LG, XL, 2XL, 3XL, \
                     or pass 'WIDTH HEIGHT' for a custom size. Falling back to default {MAP_SIZE}."
                );
                MAP_SIZE
            }
        },
        [w, h] => match (w.parse::<i32>(), h.parse::<i32>()) {
            (Ok(w), Ok(h)) if w > 0 && h > 0 => MapSize::Custom(w, h),
            _ => {
                eprintln!(
                    "Could not parse custom size '{w} {h}' as two positive integers — \
                     falling back to default {MAP_SIZE}."
                );
                MAP_SIZE
            }
        },
        _ => {
            eprintln!(
                "Too many arguments — usage: profile_run [PRESET | WIDTH HEIGHT]. \
                 Falling back to default {MAP_SIZE}."
            );
            MAP_SIZE
        }
    }
}

/// Fraction of tiles that are non-walkable obstacles (like "x" cells in a CSV map).
const OBSTACLE_DENSITY: f64 = 0.15;

/// Textual layout is only printed when both dimensions are below this —
/// past that it's unreadable noise rather than something you'd want to eyeball.
const ASCII_PRINT_THRESHOLD: i32 = 21;

/// Deterministic xorshift PRNG so runs are reproducible without pulling
/// `rand` into a profiling-only binary.
struct Xorshift(u64);
impl Xorshift {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// Float in [0.0, 1.0)
    fn unit_f64(&mut self) -> f64 {
        (self.next_u64() % 1_000_000) as f64 / 1_000_000.0
    }
}

/// All 8 directions. Weight assignment (1.0 orthogonal / 2.1 diagonal) now
/// lives entirely in update_neighbour — no duplicated offsets/weights here.
const ALL_NEIGHBOURS: [Neighbour; 8] = [
    Neighbour::Left,
    Neighbour::TopLeft,
    Neighbour::Top,
    Neighbour::TopRight,
    Neighbour::Right,
    Neighbour::BottomRight,
    Neighbour::Bottom,
    Neighbour::BottomLeft,
];

/// Overwrites the current terminal line with a percentage-based progress message.
/// Used for the two graph-construction passes, where we control the loop and can
/// report real progress.
fn print_progress(label: &str, current: usize, total: usize, start: Instant) {
    let pct = if total == 0 {
        100
    } else {
        current * 100 / total
    };
    print!(
        "\r{label}: {pct:>3}% ({current}/{total}) elapsed {:.2}s   ",
        start.elapsed().as_secs_f64()
    );
    let _ = std::io::stdout().flush();
}

/// Reports progress at most every `step` items (plus always on the last item),
/// so printing/flushing itself doesn't dominate the timing on fast passes.
fn should_report(current: usize, total: usize, step: usize) -> bool {
    current == total || current % step.max(1) == 0
}

/// Spawns a background thread that prints a live elapsed-time counter until
/// `done` is set. Used for dijkstra_path itself, which is a single opaque
/// call with no progress callback in the current library API — so a
/// percentage isn't available here, only "it's running, and here's how long
/// it's taken so far".
fn spawn_elapsed_spinner(
    label: &'static str,
    done: Arc<AtomicBool>,
    start: Instant,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        while !done.load(Ordering::Relaxed) {
            print!(
                "\r{label}: running, elapsed {:.2}s   ",
                start.elapsed().as_secs_f64()
            );
            let _ = std::io::stdout().flush();
            thread::sleep(Duration::from_millis(100));
        }
        print!(
            "\r{label}: done, elapsed {:.2}s        \n",
            start.elapsed().as_secs_f64()
        );
        let _ = std::io::stdout().flush();
    })
}

/// Builds the walkable/non-walkable layout first (so neighbour lookups during
/// edge construction can check walkability without borrowing the graph).
fn build_walkable_mask(rng: &mut Xorshift, width: i32, height: i32) -> Vec<Vec<bool>> {
    (0..height)
        .map(|_| {
            (0..width)
                .map(|_| rng.unit_f64() >= OBSTACLE_DENSITY)
                .collect()
        })
        .collect()
}

fn build_tile_map_graph(width: i32, height: i32) -> (Graph<(i32, i32), f32>, Vec<Vec<bool>>) {
    let mut rng = Xorshift(0x9E3779B97F4A7C15);
    let walkable = build_walkable_mask(&mut rng, width, height);
    let mut graph: Graph<(i32, i32), f32> = Graph::default();
    let total = (width * height) as usize;
    let report_step = (total / 20).max(1); // ~20 progress updates per pass

    // Pass 1: insert every walkable tile as a node with no edges yet.
    // update_neighbour requires both the origin and destination node to
    // already exist in the graph, so edges can't be wired up in the same
    // pass as node insertion.
    let pass1_start = Instant::now();
    let mut processed = 0usize;
    for y in 0..height {
        for x in 0..width {
            processed += 1;
            if walkable[y as usize][x as usize] {
                let id = (x, y);
                graph.insert(
                    id,
                    Node {
                        id,
                        weight: 0.0,
                        neighbours: Vec::with_capacity(8),
                    },
                );
            }
            if should_report(processed, total, report_step) {
                print_progress("Building graph (nodes)", processed, total, pass1_start);
            }
        }
    }
    println!();

    // Pass 2: wire up edges via the real update_neighbour, so weight
    // assignment (1.0 orthogonal / 2.1 diagonal) is exactly what
    // csv::load::LoadCSV produces, not a hand-copied approximation.
    // Errors here just mean "neighbour is out of bounds or non-walkable" —
    // expected at map edges and around obstacles, so they're discarded.
    let pass2_start = Instant::now();
    let mut processed = 0usize;
    for y in 0..height {
        for x in 0..width {
            processed += 1;
            if walkable[y as usize][x as usize] {
                let id = (x, y);
                for neighbour in ALL_NEIGHBOURS {
                    let _ = update_neighbour(&mut graph, id, neighbour);
                }
            }
            if should_report(processed, total, report_step) {
                print_progress("Building graph (edges)", processed, total, pass2_start);
            }
        }
    }
    println!();

    (graph, walkable)
}

/// Nearest walkable tile to (x, y), scanning outward in raster order.
/// Used to guarantee start/end are actually reachable even with obstacles.
fn nearest_walkable(
    walkable: &[Vec<bool>],
    width: i32,
    height: i32,
    from: (i32, i32),
) -> (i32, i32) {
    if walkable[from.1 as usize][from.0 as usize] {
        return from;
    }
    for y in 0..height {
        for x in 0..width {
            if walkable[y as usize][x as usize] {
                return (x, y);
            }
        }
    }
    from
}

/// Prints an ASCII rendering of the graph: `.` walkable, `#` obstacle,
/// `S` start node, `E` end node. Only called when both dimensions are
/// below ASCII_PRINT_THRESHOLD — see the check in main().
fn print_ascii_graph(
    walkable: &[Vec<bool>],
    width: i32,
    height: i32,
    start: (i32, i32),
    end: (i32, i32),
) {
    println!("\nGraph layout ({width}x{height}) — S = start, E = end, . = walkable, # = obstacle:");
    for y in 0..height {
        let mut line = String::with_capacity(width as usize);
        for x in 0..width {
            let pos = (x, y);
            let ch = if pos == start {
                'S'
            } else if pos == end {
                'E'
            } else if walkable[y as usize][x as usize] {
                '.'
            } else {
                '#'
            };
            line.push(ch);
        }
        println!("{line}");
    }
    println!();
}

fn main() {
    #[cfg(feature = "dhat-heap")]
    let _profiler = dhat::Profiler::new_heap();

    let map_size = parse_map_size_from_args();
    let (width, height) = map_size.dimensions();

    println!(
        "Profiling run starting: {map_size} tile map, {:.0}% obstacles",
        OBSTACLE_DENSITY * 100.0
    );

    let build_start = Instant::now();
    let (graph, walkable) = build_tile_map_graph(width, height);
    let build_elapsed = build_start.elapsed();

    let start_node = nearest_walkable(&walkable, width, height, (0, 0));
    let end_node = nearest_walkable(&walkable, width, height, (width - 1, height - 1));

    if width < ASCII_PRINT_THRESHOLD && height < ASCII_PRINT_THRESHOLD {
        print_ascii_graph(&walkable, width, height, start_node, end_node);
    } else {
        println!(
            "Graph is {width}x{height}, at or above the {ASCII_PRINT_THRESHOLD}x{ASCII_PRINT_THRESHOLD} \
             textual-print threshold — skipping ASCII layout (it would just be noise at this size)."
        );
    }

    let solve_start = Instant::now();
    let solve_done = Arc::new(AtomicBool::new(false));
    let spinner = spawn_elapsed_spinner("Solving", Arc::clone(&solve_done), solve_start);
    let result = dijkstra_path(&graph, start_node, end_node);
    solve_done.store(true, Ordering::Relaxed);
    let _ = spinner.join();
    let solve_elapsed = solve_start.elapsed();

    match result {
        Ok(path) => {
            println!(
                "tile map {}x{} ({} walkable nodes, {:.0}% obstacles) | build: {:?} | solve: {:?} | path len: {} | total weight: {}",
                width,
                height,
                graph.len(),
                OBSTACLE_DENSITY * 100.0,
                build_elapsed,
                solve_elapsed,
                path.steps.len(),
                path.weight
            );
        }
        Err(e) => {
            eprintln!("dijkstra_path failed: {:?}", e);
        }
    }
}
