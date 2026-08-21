use std::{fmt::Debug, sync::Arc};

use crate::node::{Id, NodeConnection, NodeId, NodeWeight, Weight};

#[derive(Debug, Clone)]
pub struct Node<I: NodeId, W: NodeWeight> {
    pub id: Id<I>,
    pub weight: Weight<W>,
    pub neighbours: Arc<[NodeConnection<I, W>]>,
}

impl<I: NodeId, W: NodeWeight> Node<I, W> {
    pub fn new<NewId, NewWeight>(id: NewId, weight: NewWeight) -> Self
    where
        NewId: Into<Arc<I>>,
        NewWeight: Into<Arc<W>>,
    {
        Self {
            id: id.into(),
            weight: weight.into(),
            neighbours: Arc::new([]),
        }
    }

    pub fn builder() -> NodeBuilder<I, W> {
        NodeBuilder::new()
    }

    pub fn with_neighbours<Id, NewWeight, NeighboursList>(
        id: Id,
        weight: NewWeight,
        neighbours: NeighboursList,
    ) -> Self
    where
        Id: Into<Arc<I>>,
        NewWeight: Into<Arc<W>>,
        NeighboursList: Into<Arc<[NodeConnection<I, W>]>>,
    {
        Self {
            id: id.into(),
            weight: weight.into(),
            neighbours: neighbours.into(),
        }
    }
}

impl<I: NodeId, W: NodeWeight> Default for Node<I, W> {
    fn default() -> Self {
        Node {
            id: Arc::new(I::default()),
            weight: Arc::new(W::default()),
            neighbours: vec![].into(),
        }
    }
}

impl<I: NodeId, W: NodeWeight> PartialEq for Node<I, W> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.weight == other.weight && self.neighbours == other.neighbours
    }
}

#[derive(Debug)]
pub struct NodeBuilder<I: NodeId, W: NodeWeight> {
    pub id: Option<Id<I>>,
    pub weight: Option<Weight<W>>,
    pub neighbours: Vec<NodeConnection<I, W>>,
}

impl<I: NodeId, W: NodeWeight> Default for NodeBuilder<I, W> {
    fn default() -> Self {
        NodeBuilder {
            id: None,
            weight: None,
            neighbours: vec![],
        }
    }
}

impl<I: NodeId, W: NodeWeight> NodeBuilder<I, W> {
    pub fn new() -> Self {
        NodeBuilder::default()
    }

    pub fn id<NewId>(mut self, id: NewId) -> Self
    where
        NewId: Into<Id<I>>,
    {
        self.id = Some(id.into());
        self
    }

    pub fn weight<NewWeight>(mut self, weight: NewWeight) -> Self
    where
        NewWeight: Into<Weight<W>>,
    {
        self.weight = Some(weight.into());
        self
    }

    pub fn edge(mut self, edge: NodeConnection<I, W>) -> Self {
        self.neighbours.push(edge);
        self
    }

    pub fn build(self) -> Node<I, W> {
        Node {
            id: self.id.unwrap_or_default(),
            weight: self.weight.unwrap_or_default(),
            neighbours: self.neighbours.into(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::node::NodeBuilder;

    #[test]
    fn test_node_builder() {
        let node_a = NodeBuilder::new().id((0, 0)).weight(1.0).build();

        // assert_eq!(4, 2);

        assert_eq!(node_a.id, (0, 0).into());
        assert_eq!(node_a.weight, 1.0.into());
        assert_eq!(node_a.neighbours, vec![].into())
    }
}
