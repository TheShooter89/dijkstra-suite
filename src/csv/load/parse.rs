use std::{fmt::Display, str::FromStr};

use crate::{
    error::DijkstraError,
    graph::Graph,
    node::{Node, NodeWeight},
};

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
                    (current_row_id, line).into(),
                    Node {
                        id: (current_row_id, line).into(),
                        weight: weight.into(),
                        neighbours: vec![].into(),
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
        csv::load::parse::{PositionKind, parse_row},
        graph::Graph,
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
}
