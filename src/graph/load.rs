use std::{
    fs::File,
    io::{BufRead, BufReader},
    str::FromStr,
};

use crate::{
    error::DijkstraError,
    graph::{
        Graph,
        utils::{Neighbour, parse_row, update_neighbour, update_neighbour_inwards},
    },
    node::{Node, NodeConnection, NodeId, NodeWeight},
    strategy::LoadDataStrategy,
    v1::strategy::DijkstraAlgorithm,
};

#[derive(Debug, Default)]
pub struct LoadCSV {}

impl LoadDataStrategy for LoadCSV {
    type Opts = LoadCSVOptions;
    type Source = String;
    type Output = Graph<(i32, i32), f32>;

    // comment out below function to make the test fail
    // and print the error message
    fn run(source: Self::Source, options: Self::Opts) -> Result<Self::Output, DijkstraError> {
        let file = File::open(&source).unwrap();
        let reader = BufReader::new(file);

        let mut graph = Self::Output::default();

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

            let current_line: i32 = current_line.try_into().unwrap_or_default();

            if current_line == 0 && options.has_header {
                println!("HEADER LINE");
                continue;
            }

            println!("#{}", current_line);

            let nodes_row: Vec<&str> = line.split(",").collect();
            println!("row: {:#?}", nodes_row);

            let parsed_row = parse_row(nodes_row.clone(), current_line, &mut graph)?;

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
        println!("{:#?}", graph);
        println!("########## END FINAL GRAPH ##########");

        // println!("FINAL GRAPH: {:#?}", graph);
        println!("NODE (0, 0): {:#?}", graph.get(&(0, 0)));
        println!("NODE (2, 1): {:#?}", graph.get(&(2, 1)));

        Ok(graph)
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

#[derive(Debug, PartialEq)]
pub enum PositionKind<W: NodeWeight + FromStr = f32> {
    Walkable(W),
    NotWalkable,
}

impl<W: NodeWeight + FromStr> Default for PositionKind<W> {
    fn default() -> Self {
        PositionKind::Walkable(W::default())
    }
}

impl<W: NodeWeight + FromStr> From<String> for PositionKind<W> {
    fn from(value: String) -> Self {
        if value == "x".to_string() || value == "X".to_string() {
            return PositionKind::NotWalkable;
        }

        PositionKind::Walkable(W::from_str(&value).unwrap_or_default())
    }
}

impl<W: NodeWeight + FromStr> FromStr for PositionKind<W> {
    type Err = DijkstraError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "x" || s == "X" {
            return Ok(PositionKind::NotWalkable);
        }

        let weight = W::from_str(s).unwrap_or_default();

        Ok(PositionKind::Walkable(weight))
    }
}

#[cfg(test)]
mod test {
    use crate::{
        dijkstra_path,
        graph::load::{LoadCSV, LoadCSVOptions},
        strategy::LoadStrategy,
    };

    #[test]
    fn test_load_csv_strategy() {
        let file_path: String = "assets/example.csv".into();

        let graph = LoadStrategy::execute::<LoadCSV>(file_path.clone()).unwrap();

        // let opts = LoadCSVOptions { has_header: true };
        // LoadStrategy::execute_with_opts::<LoadCSV>(file_path, opts);
        let path = dijkstra_path(&graph, (1, 0), (3, 3));
        println!("FASTEST PATH: {:#?}", path);

        assert_eq!(4, 2);
    }
}
