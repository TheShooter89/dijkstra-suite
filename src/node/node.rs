use std::{
    fmt::Debug,
    hash::Hash,
    ops::{Add, Deref, Div, Mul, Rem, Sub},
    sync::Arc,
};

use crate::node::{NodeConnection, NodeId, NodeWeight};

#[derive(Debug, Clone)]
pub struct Node<I: NodeId, W: NodeWeight> {
    pub id: Arc<I>,
    pub weight: W,
    pub neighbours: Arc<[NodeConnection<I, W>]>,
}

impl<I: NodeId, W: NodeWeight> Node<I, W> {
    pub fn new<Id>(id: Id, weight: W) -> Self
    where
        Id: Into<Arc<I>>,
    {
        Self {
            id: id.into(),
            weight,
            neighbours: Arc::new([]),
        }
    }

    pub fn with_neighbours<Id, NeighboursList>(
        id: Id,
        weight: W,
        neighbours: NeighboursList,
    ) -> Self
    where
        Id: Into<Arc<I>>,
        NeighboursList: Into<Arc<[NodeConnection<I, W>]>>,
    {
        Self {
            id: id.into(),
            weight,
            neighbours: neighbours.into(),
        }
    }
}

impl<I: NodeId, W: NodeWeight> Default for Node<I, W> {
    fn default() -> Self {
        Node {
            id: Arc::new(I::default()),
            weight: W::default(),
            neighbours: vec![].into(),
        }
    }
}

impl<I: NodeId, W: NodeWeight> PartialEq for Node<I, W> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.weight == other.weight && self.neighbours == other.neighbours
    }
}
