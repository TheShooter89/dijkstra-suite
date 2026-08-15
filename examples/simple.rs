#[cfg(feature = "csv")]
use dijkstra_suite::{csv::load::LoadCSV, node::NodeId, strategy::LoadStrategy};
use dijkstra_suite::{dijkstra_path, graph::Graph};

extern crate dijkstra_suite;

#[cfg(feature = "csv")]
fn csv_example(path: &str, start: (i32, i32), end: (i32, i32)) {
    let (graph, (columns, rows)) = LoadStrategy::execute::<LoadCSV>(path.into()).unwrap();
    println!("GRAPH LOADED");

    // let opts = LoadCSVOptions { has_header: true };
    // LoadStrategy::execute_with_opts::<LoadCSV>(file_path, opts);
    // let path = dijkstra_path(&graph, (0, 1), (3, 3));
    let path = dijkstra_path(&graph, start, end);
    // let path = dijkstra_path(&graph, (0, 2), (15, 7));
    println!("FASTEST PATH: {:#?}", path);
    println!("columns: {:#?}", columns);
    println!("rows: {:#?}", rows);
}

fn main() {
    let graph: Graph<String, i32> = Graph::default();
    let start = "A".to_string();
    let end = "B".to_string();

    let _shortest_path = dijkstra_path(&graph, start, end);

    let file_path: String = "assets/example_2.csv".into();
    println!("file_path: {:#?}", file_path);

    #[cfg(feature = "csv")]
    csv_example(&file_path, (0, 1), (3, 3));
    // let (graph, (columns, rows)) = LoadStrategy::execute::<LoadCSV>(file_path.clone()).unwrap();
    // #[cfg(feature = "csv")]
    // println!("GRAPH LOADED");
    //
    // // let opts = LoadCSVOptions { has_header: true };
    // // LoadStrategy::execute_with_opts::<LoadCSV>(file_path, opts);
    // #[cfg(feature = "csv")]
    // let path = dijkstra_path(&graph, (0, 1), (3, 3));
    // // let path = dijkstra_path(&graph, (0, 2), (15, 7));
    // #[cfg(feature = "csv")]
    // println!("FASTEST PATH: {:#?}", path);
    // #[cfg(feature = "csv")]
    // println!("columns: {:#?}", columns);
    // #[cfg(feature = "csv")]
    // println!("rows: {:#?}", rows);
}
