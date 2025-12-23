use std::cmp;

// We use a simplified Actor ID (just a usize) for this example.
type ActorId = usize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GCounter {
    id: ActorId,
    counts: Vec<u64>,
}

impl GCounter {
    /// Create a new GCounter for a specific actor (node)
    pub fn new(id: ActorId, num_nodes: usize) -> Self {
        GCounter {
            id,
            counts: vec![0; num_nodes],
        }
    }

    /// Increment the counter for this specific actor
    pub fn increment(&mut self) {
        self.counts[self.id] += 1;
    }

    /// Get the current total value of the counter
    pub fn value(&self) -> u64 {
        self.counts.iter().sum()
    }

    /// Merge another GCounter into this one (idempotent, commutative, associative)
    pub fn merge(&mut self, other: &GCounter) {
        // Ensure vectors are same length or handle dynamic resizing (omitted for brevity)
        for (i, count) in self.counts.iter_mut().enumerate() {
            if i < other.counts.len() {
                *count = cmp::max(*count, other.counts[i]);
            }
        }
    }
}

// Example Usage
fn main() {
    let mut node_a = GCounter::new(0, 2); // Node 0
    let mut node_b = GCounter::new(1, 2); // Node 1

    node_a.increment(); // A: [1, 0] -> val 1
    node_b.increment(); // B: [0, 1] -> val 1
    node_b.increment(); // B: [0, 2] -> val 2

    // Simulate network sync: A receives B's state
    node_a.merge(&node_b); // A: max([1,0], [0,2]) -> [1, 2] -> val 3

    println!("Node A value after merge: {}", node_a.value());
}