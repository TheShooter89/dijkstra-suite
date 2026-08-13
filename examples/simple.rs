#[cfg(feature = "csv")]
use dijkstra_suite::{csv::load::LoadCSV, strategy::LoadStrategy};
use dijkstra_suite::{dijkstra_path, graph::Graph};

extern crate dijkstra_suite;

fn main() {
    let graph: Graph<String, i32> = Graph::default();
    let start = "A".to_string();
    let end = "B".to_string();

    let _shortest_path = dijkstra_path(&graph, start, end);

    let file_path: String = "assets/example.csv".into();

    #[cfg(feature = "csv")]
    let (graph, (columns, rows)) = LoadStrategy::execute::<LoadCSV>(file_path.clone()).unwrap();

    // let opts = LoadCSVOptions { has_header: true };
    // LoadStrategy::execute_with_opts::<LoadCSV>(file_path, opts);
    #[cfg(feature = "csv")]
    let path = dijkstra_path(&graph, (0, 2), (15, 7));
    #[cfg(feature = "csv")]
    println!("FASTEST PATH: {:#?}", path);
    #[cfg(feature = "csv")]
    println!("columns: {:#?}", columns);
    #[cfg(feature = "csv")]
    println!("rows: {:#?}", rows);
}
