use std::{
    fs::File,
    io::{BufRead, BufReader},
    str::FromStr,
};

pub mod parse;
pub mod update;

use crate::{
    csv::load::{
        parse::{PositionKind, parse_row},
        update::{Neighbour, update_neighbour, update_neighbour_inwards},
    },
    error::DijkstraError,
    graph::Graph,
    strategy::LoadDataStrategy,
};

#[derive(Debug, Default)]
pub struct LoadCSV {}

impl LoadDataStrategy for LoadCSV {
    type Opts = LoadCSVOptions;
    type Source = String;
    type Output = (Graph<(i32, i32), f32>, (i32, i32));

    // comment out below function to make the test fail
    // and print the error message
    fn run(source: Self::Source, options: Self::Opts) -> Result<Self::Output, DijkstraError> {
        let file = File::open(&source).map_err(|e| {
            DijkstraError::DataLoadError(format!("error opening file {}: {}", source, e,))
        })?;
        let reader = BufReader::new(file);

        let mut graph: Graph<(i32, i32), f32> = Graph::default();
        // let mut graph = Self::Output::default();

        let mut columns = 0;
        let mut rows = 0;

        for (current_line, line) in reader.lines().enumerate() {
            let line = line.map_err(|e| {
                DijkstraError::DataLoadError(format!(
                    "error reading source file line #{}",
                    current_line
                ))
            })?;
            println!("line: {}", line);

            let line_length: i32 = line.len().try_into().unwrap_or_default();
            println!("line_length: {}", line_length);

            // set the columns number to the longest line parsed
            // if line_length > columns {
            //     columns = line_length;
            // }
            // println!("[LOAD STRATEGY] columns: {}", columns);

            // increment rows to get the total row count at the end of parsing
            rows += 1;
            println!("[LOAD STRATEGY] rows: {}", rows);

            let current_line: i32 = current_line.try_into().unwrap_or_default();

            if current_line == 0 && options.has_header {
                println!("HEADER LINE");
                continue;
            }

            println!("#{}", current_line);

            let nodes_row: Vec<&str> = line.split(",").collect();
            println!("row: {:#?}", nodes_row);

            let parsed_row = parse_row(nodes_row.clone(), current_line, &mut graph)?;

            let line_length: i32 = parsed_row.len().try_into().unwrap_or_default();
            println!("line_length: {}", line_length);

            // set the columns number to the longest line parsed
            if line_length > columns {
                columns = line_length;
            }
            println!("[LOAD STRATEGY] columns: {}", columns);

            println!("BEFORE parsed row: {:#?}", parsed_row);

            for (current_column, ((current_x, current_y), position)) in
                parsed_row.iter().enumerate()
            {
                match position {
                    PositionKind::NotWalkable => continue,
                    PositionKind::Walkable(weight) => {
                        //
                        let (node_x, node_y) = (*current_x, *current_y);
                        let neighbours_to_update = vec![
                            // neighbours to update
                            Neighbour::Left,
                            Neighbour::TopLeft,
                            Neighbour::Top,
                            Neighbour::TopRight,
                            Neighbour::Right,
                            Neighbour::BottomRight,
                            Neighbour::Bottom,
                            Neighbour::BottomLeft,
                        ];

                        for neighbour in neighbours_to_update {
                            let outward_update =
                                update_neighbour(&mut graph, (node_x, node_y), neighbour);
                            let inward_update =
                                update_neighbour_inwards(&mut graph, (node_x, node_y), neighbour);

                            if let Err(e) = outward_update {
                                println!(
                                    "[ERROR OUTWARD UPDATE]\nnode: ({}, {})\nneighbour: {}\nerror: {}",
                                    node_x, node_y, neighbour, e
                                );
                            }

                            if let Err(e) = inward_update {
                                println!(
                                    "[ERROR OUTWARD UPDATE]\nnode: ({}, {})\nneighbour: {}\nerror: {}",
                                    node_x, node_y, neighbour, e
                                );
                            }
                        }

                        // update_neighbour(&mut graph, (node_x, node_y), Neighbour::Left);
                        // update_neighbour(&mut graph, (node_x, node_y), Neighbour::TopLeft);
                        // update_neighbour(&mut graph, (node_x, node_y), Neighbour::Top);
                    } // PositionKind::NotWalkable => continue,
                }
            }
        }

        println!("########## FINAL GRAPH ##########");
        // println!("{:#?}", graph);
        println!("########## END FINAL GRAPH ##########");

        // println!("FINAL GRAPH: {:#?}", graph);
        println!("NODE (0, 0): {:#?}", graph.get(&(0, 0)));
        println!("NODE (2, 1): {:#?}", graph.get(&(2, 1)));

        Ok((graph, (columns, rows)))
    }
}

#[derive(Debug)]
pub struct LoadCSVOptions {
    has_header: bool,
}

impl Default for LoadCSVOptions {
    fn default() -> Self {
        LoadCSVOptions { has_header: false }
    }
}

#[cfg(test)]
mod test {
    use crate::{
        csv::load::{LoadCSV, LoadCSVOptions},
        dijkstra_path,
        strategy::LoadStrategy,
    };

    #[test]
    fn test_load_csv_strategy() {
        let file_path: String = "assets/example.csv".into();

        let (graph, (columns, rows)) = LoadStrategy::execute::<LoadCSV>(file_path.clone()).unwrap();

        // let opts = LoadCSVOptions { has_header: true };
        // LoadStrategy::execute_with_opts::<LoadCSV>(file_path, opts);
        let path = dijkstra_path(&graph, (0, 2), (15, 7));
        println!("FASTEST PATH: {:#?}", path);
        println!("columns: {:#?}", columns);
        println!("rows: {:#?}", rows);

        assert_eq!(4, 2)
    }
}
