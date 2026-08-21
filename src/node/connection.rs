use std::{
    fmt::Debug,
    hash::Hash,
    ops::{Add, Deref, Div, Mul, Rem, Sub},
    sync::Arc,
};

use crate::node::{NodeId, NodeWeight};

#[derive(Debug, Clone)]
pub struct NodeConnection<I: NodeId, W: NodeWeight> {
    pub from: I,
    pub to: I,
    pub weight: W,
}

impl<I: NodeId, W: NodeWeight> Default for NodeConnection<I, W> {
    fn default() -> Self {
        NodeConnection {
            from: I::default(),
            to: I::default(),
            weight: W::default(),
        }
    }
}

impl<I: NodeId, W: NodeWeight> AsRef<NodeConnection<I, W>> for NodeConnection<I, W> {
    fn as_ref(&self) -> &NodeConnection<I, W> {
        self
    }
}

impl<I: NodeId, W: NodeWeight> PartialEq for NodeConnection<I, W> {
    fn eq(&self, other: &Self) -> bool {
        self.from == other.from && self.to == other.to && self.weight == other.weight
    }
}

impl<I: NodeId, W: NodeWeight> Eq for NodeConnection<I, W> {}

impl<I: NodeId, W: NodeWeight> Ord for NodeConnection<I, W> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.weight.partial_cmp(&other.weight).expect("bla")
    }
}

impl<I: NodeId, W: NodeWeight> PartialOrd for NodeConnection<I, W> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::node::Node;

    #[test]
    fn test_node() {
        let node_a = Node {
            weight: 1.into(),
            ..Default::default()
        };

        // let node_b = Node {
        //     id: (0, 0).into(),
        //     weight: 1,
        //     neighbours: vec![],
        // };

        let node_b = Node::new((0, 0), 1);

        let node_c: Node<(i32, i32), i32> = Node::default();

        assert_eq!(node_a, node_b);
        assert_eq!(node_c.weight, 0.into())
    }

    #[test]
    fn test_node_float() {
        let node_a: Node<(i32, i32), f64> = Node {
            weight: 1.0.into(),
            ..Default::default()
        };

        let node_b = Node::new((0, 0), 1.0);

        let node_c: Node<(i32, i32), f32> = Node::default();

        assert_eq!(node_a, node_b);
        assert_eq!(node_c.weight, 0.0.into())
    }
}
