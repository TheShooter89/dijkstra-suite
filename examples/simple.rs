use dijkstra_suite::{csv::load::LoadCSV, dijkstra_path, graph::Graph, strategy::LoadStrategy};

extern crate dijkstra_suite;

fn main() {
    let graph: Graph<String, i32> = Graph::default();
    let start = "A".to_string();
    let end = "B".to_string();

    let _shortest_path = dijkstra_path(&graph, start, end);

    let file_path: String = "assets/example.csv".into();

    let (graph, (columns, rows)) = LoadStrategy::execute::<LoadCSV>(file_path.clone()).unwrap();

    // let opts = LoadCSVOptions { has_header: true };
    // LoadStrategy::execute_with_opts::<LoadCSV>(file_path, opts);
    let path = dijkstra_path(&graph, (0, 2), (15, 7));
    println!("FASTEST PATH: {:#?}", path);
    println!("columns: {:#?}", columns);
    println!("rows: {:#?}", rows);
}
