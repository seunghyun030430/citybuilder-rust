#[derive(Debug, Copy, Clone, PartialEq)]
pub struct GraphLink<State> {
    pub to: State,
    pub cost: f32,
}

impl<State> GraphLink<State> {
    pub fn new(to: State, cost: f32) -> Self {
        Self { to, cost }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct GraphPath<State> {
    pub states: Vec<State>,
    pub cost: f32,
}

pub trait Graph {
    type State: Copy + Eq;

    fn neighbors(&self, state: Self::State) -> Vec<GraphLink<Self::State>>;

    fn dijkstra<F>(&self, start: Self::State, is_goal: F) -> Option<GraphPath<Self::State>>
    where
        Self: Sized,
        F: Fn(Self::State) -> bool,
    {
        self.astar(start, is_goal, |_| 0.0)
    }

    fn astar<F, H>(
        &self,
        start: Self::State,
        is_goal: F,
        estimate_remaining_cost: H,
    ) -> Option<GraphPath<Self::State>>
    where
        Self: Sized,
        F: Fn(Self::State) -> bool,
        H: Fn(Self::State) -> f32,
    {
        let mut search = GraphSearch::new(start, estimate_remaining_cost(start).max(0.0));

        loop {
            let Some(current_index) = search.next_unsettled_index() else {
                break;
            };

            let current = search.states[current_index];
            if !search.costs[current_index].is_finite() {
                return None;
            }
            if is_goal(current) {
                return Some(search.reconstruct_path(current_index));
            }

            search.settled[current_index] = true;
            for link in self.neighbors(current) {
                if !link.cost.is_finite() || link.cost.is_sign_negative() {
                    continue;
                }
                let cost = search.costs[current_index] + link.cost;
                search.relax(
                    link.to,
                    cost,
                    cost + estimate_remaining_cost(link.to).max(0.0),
                    current_index,
                );
            }
        }

        None
    }
}

struct GraphSearch<State> {
    states: Vec<State>,
    costs: Vec<f32>,
    estimated_total_costs: Vec<f32>,
    previous: Vec<Option<usize>>,
    settled: Vec<bool>,
}

impl<State: Copy + Eq> GraphSearch<State> {
    fn new(start: State, estimated_total_cost: f32) -> Self {
        Self {
            states: vec![start],
            costs: vec![0.0],
            estimated_total_costs: vec![estimated_total_cost],
            previous: vec![None],
            settled: vec![false],
        }
    }

    fn next_unsettled_index(&self) -> Option<usize> {
        (0..self.states.len())
            .filter(|index| !self.settled[*index])
            .min_by(|a, b| {
                self.estimated_total_costs[*a].total_cmp(&self.estimated_total_costs[*b])
            })
    }

    fn relax(&mut self, state: State, cost: f32, estimated_total_cost: f32, previous_index: usize) {
        if let Some(index) = self.states.iter().position(|existing| *existing == state) {
            if !self.settled[index] && cost < self.costs[index] {
                self.costs[index] = cost;
                self.estimated_total_costs[index] = estimated_total_cost;
                self.previous[index] = Some(previous_index);
            }
            return;
        }

        self.states.push(state);
        self.costs.push(cost);
        self.estimated_total_costs.push(estimated_total_cost);
        self.previous.push(Some(previous_index));
        self.settled.push(false);
    }

    fn reconstruct_path(&self, destination_index: usize) -> GraphPath<State> {
        let mut path = Vec::new();
        let mut cursor = Some(destination_index);
        while let Some(index) = cursor {
            path.push(self.states[index]);
            cursor = self.previous[index];
        }
        path.reverse();
        GraphPath {
            states: path,
            cost: self.costs[destination_index],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Copy, Clone, PartialEq, Eq)]
    struct Node(u8);

    struct SmallGraph;

    impl Graph for SmallGraph {
        type State = Node;

        fn neighbors(&self, state: Self::State) -> Vec<GraphLink<Self::State>> {
            match state.0 {
                0 => vec![GraphLink::new(Node(1), 5.0), GraphLink::new(Node(2), 1.0)],
                1 => vec![GraphLink::new(Node(3), 1.0)],
                2 => vec![GraphLink::new(Node(1), 1.0), GraphLink::new(Node(3), 10.0)],
                _ => Vec::new(),
            }
        }
    }

    #[test]
    fn dijkstra_returns_the_lowest_cost_path() {
        let path = SmallGraph
            .dijkstra(Node(0), |node| node == Node(3))
            .expect("path");

        assert_eq!(path.states, vec![Node(0), Node(2), Node(1), Node(3)]);
        assert_eq!(path.cost, 3.0);
    }

    #[test]
    fn astar_uses_the_same_graph_contract() {
        let path = SmallGraph
            .astar(Node(0), |node| node == Node(3), |_| 0.0)
            .expect("path");

        assert_eq!(path.states, vec![Node(0), Node(2), Node(1), Node(3)]);
        assert_eq!(path.cost, 3.0);
    }
}
