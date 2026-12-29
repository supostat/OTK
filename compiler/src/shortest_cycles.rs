use std::collections::{BTreeMap, VecDeque};

struct RemainingNodes {
    targets: Vec<Vec<usize>>,
    sources: Vec<Vec<usize>>,
    target_count: Vec<usize>,
    source_count: Vec<usize>,
    is_removed: Vec<bool>,
}

impl RemainingNodes {
    fn of(targets: Vec<Vec<usize>>) -> RemainingNodes {
        let mut sources = vec![Vec::new(); targets.len()];
        for (node, targets_of_node) in targets.iter().enumerate() {
            for target in targets_of_node {
                sources[*target].push(node);
            }
        }
        RemainingNodes {
            target_count: lengths(&targets),
            source_count: lengths(&sources),
            is_removed: vec![false; targets.len()],
            targets,
            sources,
        }
    }

    fn remove_those_in_no_cycle(&mut self) {
        for node in 0..self.is_removed.len() {
            if self.target_count[node] == 0 || self.source_count[node] == 0 {
                self.remove(node);
            }
        }
    }

    fn remove(&mut self, node: usize) {
        let mut waiting = vec![node];
        while let Some(next) = waiting.pop() {
            if self.is_removed[next] {
                continue;
            }
            self.is_removed[next] = true;
            for source in &self.sources[next] {
                self.target_count[*source] -= 1;
                if self.target_count[*source] == 0 {
                    waiting.push(*source);
                }
            }
            for target in &self.targets[next] {
                self.source_count[*target] -= 1;
                if self.source_count[*target] == 0 {
                    waiting.push(*target);
                }
            }
        }
    }

    fn shortest_cycle_from(&self, first: usize) -> Option<Vec<usize>> {
        let mut source_on_path = BTreeMap::new();
        let mut waiting = VecDeque::from([first]);
        while let Some(node) = waiting.pop_front() {
            for target in &self.targets[node] {
                if *target == first {
                    return Some(path_to(node, first, &source_on_path));
                }
                if !self.is_removed[*target] && !source_on_path.contains_key(target) {
                    source_on_path.insert(*target, node);
                    waiting.push_back(*target);
                }
            }
        }
        None
    }
}

fn lengths(lists: &[Vec<usize>]) -> Vec<usize> {
    let mut lengths = Vec::new();
    for list in lists {
        lengths.push(list.len());
    }
    lengths
}

fn path_to(last: usize, first: usize, source_on_path: &BTreeMap<usize, usize>) -> Vec<usize> {
    let mut path = vec![last];
    let mut node = last;
    while node != first {
        node = source_on_path[&node];
        path.push(node);
    }
    path.reverse();
    path
}

pub fn shortest_cycles(targets: Vec<Vec<usize>>) -> BTreeMap<usize, Vec<usize>> {
    let node_count = targets.len();
    let mut remaining = RemainingNodes::of(targets);
    remaining.remove_those_in_no_cycle();
    let mut cycles = BTreeMap::new();
    for first in 0..node_count {
        if remaining.is_removed[first] {
            continue;
        }
        if let Some(cycle) = remaining.shortest_cycle_from(first) {
            cycles.insert(first, cycle);
        }
        remaining.remove(first);
    }
    cycles
}
