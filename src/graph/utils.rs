use std::{fmt::Display, str::FromStr};

use super::Graph;
use crate::{
    error::DijkstraError,
    graph::load::PositionKind,
    node::{Node, NodeConnection},
};

#[derive(Debug, Clone, Copy)]
pub enum Neighbour {
    Left,
    TopLeft,
    Top,
    TopRight,
    Right,
    BottomRight,
    Bottom,
    BottomLeft,
}

impl Display for Neighbour {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Neighbour::Left => write!(f, "left"),
            Neighbour::TopLeft => write!(f, "top-left"),
            Neighbour::Top => write!(f, "top"),
            Neighbour::TopRight => write!(f, "top-right"),
            Neighbour::Right => write!(f, "right"),
            Neighbour::BottomRight => write!(f, "bottom-right"),
            Neighbour::Bottom => write!(f, "bottom"),
            Neighbour::BottomLeft => write!(f, "bottom-left"),
        }
    }
}

impl From<&str> for Neighbour {
    fn from(value: &str) -> Self {
        match value {
            "left" => Neighbour::Left,
            "topleft" => Neighbour::TopLeft,
            "top-left" => Neighbour::TopLeft,
            "top" => Neighbour::Top,
            "topright" => Neighbour::TopRight,
            "top-right" => Neighbour::TopRight,
            "right" => Neighbour::Right,
            "bottomright" => Neighbour::BottomRight,
            "bottom-right" => Neighbour::BottomRight,
            "bottom" => Neighbour::Bottom,
            "bottomleft" => Neighbour::BottomLeft,
            "bottom-left" => Neighbour::BottomLeft,
            _ => Neighbour::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UpdateDirection {
    Inwards,
    Outwards,
}

pub fn update_neighbour(
    graph: &mut Graph<(i32, i32), f32>,
    id: (i32, i32),
    neighbour: Neighbour,
) -> Result<(), DijkstraError> {
    update_neighbour_on_direction(graph, id, neighbour, UpdateDirection::Outwards)
}

pub fn update_neighbour_inwards(
    graph: &mut Graph<(i32, i32), f32>,
    id: (i32, i32),
    neighbour: Neighbour,
) -> Result<(), DijkstraError> {
    update_neighbour_on_direction(graph, id, neighbour, UpdateDirection::Inwards)
}

pub fn update_neighbour_on_direction(
    graph: &mut Graph<(i32, i32), f32>,
    id: (i32, i32),
    neighbour: Neighbour,
    direction: UpdateDirection,
) -> Result<(), DijkstraError> {
    let (node_x, node_y) = id;

    graph.get_mut(&id).ok_or(DijkstraError::DataLoadError(
        "origin node does not exist in graph".into(),
    ))?;

    let mut ng_x = 0;
    let mut ng_y = 0;
    let mut connection_weight = 1.0;

    match neighbour {
        Neighbour::Left => {
            ng_x = node_x - 1;
            ng_y = node_y;
        }
        Neighbour::TopLeft => {
            ng_x = node_x - 1;
            ng_y = node_y - 1;
            connection_weight = 2.00;
        }
        Neighbour::Top => {
            ng_x = node_x;
            ng_y = node_y - 1;
        }
        Neighbour::TopRight => {
            ng_x = node_x + 1;
            ng_y = node_y - 1;
            connection_weight = 2.00;
        }
        Neighbour::Right => {
            ng_x = node_x + 1;
            ng_y = node_y;
        }
        Neighbour::BottomRight => {
            ng_x = node_x + 1;
            ng_y = node_y + 1;
            connection_weight = 2.00;
        }
        Neighbour::Bottom => {
            ng_x = node_x;
            ng_y = node_y + 1;
        }
        Neighbour::BottomLeft => {
            ng_x = node_x - 1;
            ng_y = node_y + 1;
            connection_weight = 2.00;
        }
    }

    let selected_from: (i32, i32) = match direction {
        UpdateDirection::Inwards => (ng_x, ng_y),
        UpdateDirection::Outwards => (node_x, node_y),
    };
    let selected_to: (i32, i32) = match direction {
        UpdateDirection::Inwards => (node_x, node_y),
        UpdateDirection::Outwards => (ng_x, ng_y),
    };

    graph
        .get(&selected_to)
        .ok_or(DijkstraError::DataLoadError(format!(
            "no {} neighbour found for node at position ({},{}) - destination node not found",
            neighbour, node_x, node_y
        )))?;

    let target = graph
        .get_mut(&selected_from)
        .ok_or(DijkstraError::DataLoadError(format!(
            "no {} neighbour found for node at position ({},{}) - origin node not found",
            neighbour, node_x, node_y
        )))?;

    // uncomment this if you want the connection weight to be proportional
    // to the origin node weight
    // let connection_weight = target.weight * connection_weight;

    let connection = NodeConnection {
        from: selected_from,
        to: selected_to,
        weight: connection_weight,
    };

    let is_already_present = target.neighbours.contains(&connection);

    if is_already_present {
        println!(
            "neighbour connection already present on ({}, {}) node",
            selected_from.0, selected_from.1
        );
        return Ok(());
    }

    target.neighbours.push(connection);

    Ok(())
}

pub fn parse_row(
    row: Vec<&str>,
    line: i32,
    graph: &mut Graph<(i32, i32), f32>,
) -> Result<Vec<((i32, i32), PositionKind)>, DijkstraError> {
    let mut parsed_row = vec![];

    for (current_id, current_row) in row.iter().enumerate() {
        let parsed_position = PositionKind::<f32>::from_str(current_row).unwrap_or_default();
        let current_row_id: i32 = current_id
            .try_into()
            .or(Err(DijkstraError::DataLoadError("bla row_id".into())))?;
        println!("current_row_id: {}", current_row_id);
        println!("current parsed_row: {:#?}", parsed_row);

        match parsed_position {
            PositionKind::NotWalkable => {
                parsed_row.push(((current_row_id, line), PositionKind::NotWalkable))
            }
            PositionKind::Walkable(weight) => {
                //
                println!("node in graph: {:#?}", graph.get(&(current_row_id, line)));
                graph.insert(
                    (current_row_id, line),
                    Node {
                        id: (current_row_id, line),
                        weight,
                        neighbours: vec![],
                    },
                );

                println!("node in graph: {:#?}", graph.get(&(current_row_id, line)));

                graph
                    .get(&(current_row_id, line))
                    .ok_or(DijkstraError::DataLoadError("error insert in graph".into()))?;

                // parsed_row.push(PositionKind::Walkable(weight))
                parsed_row.push(((current_row_id, line), PositionKind::Walkable(weight)))
            }
        }
    }

    println!("parsed row: {:#?}", parsed_row);
    println!("graph current state: {:#?}", graph);

    Ok(parsed_row)
}
#[cfg(test)]
mod test {
    use crate::{
        graph::{
            Graph,
            load::PositionKind,
            utils::{Neighbour, UpdateDirection, parse_row, update_neighbour_on_direction},
        },
        node::{Node, NodeConnection},
    };

    #[test]
    fn test_parse_row() {
        let mut graph: Graph<(i32, i32), f32> = Graph::default();
        let row_list = vec!["x", "1", "x", "1"];

        let parsed_row = parse_row(row_list, 0, &mut graph);
        println!("parsed_row: {:#?}", parsed_row);

        let expected_output = vec![
            ((0, 0), PositionKind::NotWalkable),
            ((1, 0), PositionKind::Walkable(1.0)),
            ((2, 0), PositionKind::NotWalkable),
            ((3, 0), PositionKind::Walkable(1.0)),
        ];
        println!("expected_output: {:#?}", expected_output);

        // assert_eq!(4, 2);

        assert_eq!(parsed_row, Ok(expected_output))
    }

    #[test]
    fn test_update_neighbour_outwards() {
        let mut graph: Graph<(i32, i32), f32> = Graph::default();

        for i in 0..3 as i32 {
            graph.insert(
                (0, i),
                Node {
                    id: (0, i),
                    weight: 1.0,
                    neighbours: vec![],
                },
            );

            graph.insert(
                (1, i),
                Node {
                    id: (1, i),
                    weight: 1.0,
                    neighbours: vec![],
                },
            );

            graph.insert(
                (2, i),
                Node {
                    id: (2, i),
                    weight: 1.0,
                    neighbours: vec![],
                },
            );
        }

        println!("graph: {:#?}", graph);

        let outwards_result = update_neighbour_on_direction(
            &mut graph,
            (1, 1),
            Neighbour::Right,
            UpdateDirection::Outwards,
        );
        println!("FINAL GRAPH: {:#?}", graph);

        let result = graph.get(&(1, 1));
        println!("result: {:#?}", result);

        let expected_neighbours = vec![
            //
            NodeConnection {
                from: (1, 1),
                to: (2, 1),
                weight: 1.0,
            },
        ];

        // assert_eq!(4, 2);

        assert_eq!(result.unwrap().neighbours, expected_neighbours);
    }

    #[test]
    fn test_update_neighbour_inwards() {
        let mut graph: Graph<(i32, i32), f32> = Graph::default();

        for i in 0..3 as i32 {
            graph.insert(
                (0, i),
                Node {
                    id: (0, i),
                    weight: 1.0,
                    neighbours: vec![],
                },
            );

            graph.insert(
                (1, i),
                Node {
                    id: (1, i),
                    weight: 1.0,
                    neighbours: vec![],
                },
            );

            graph.insert(
                (2, i),
                Node {
                    id: (2, i),
                    weight: 1.0,
                    neighbours: vec![],
                },
            );
        }

        println!("graph: {:#?}", graph);

        let outwards_result = update_neighbour_on_direction(
            &mut graph,
            (1, 1),
            Neighbour::Right,
            UpdateDirection::Inwards,
        );
        println!("FINAL GRAPH: {:#?}", graph);

        let result = graph.get(&(2, 1));
        println!("result: {:#?}", result);

        let expected_neighbours = vec![
            //
            NodeConnection {
                from: (2, 1),
                to: (1, 1),
                weight: 1.0,
            },
        ];

        // assert_eq!(4, 2);

        assert_eq!(result.unwrap().neighbours, expected_neighbours);
    }
}
