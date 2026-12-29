use std::mem;

pub fn connected_groups(targets: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut is_visited = vec![false; targets.len()];
    let mut finished = Vec::new();
    for node in 0..targets.len() {
        finished.extend(visit_from(node, targets, &mut is_visited));
    }
    let sources = sources_of(targets);
    let mut is_grouped = vec![false; targets.len()];
    let mut groups = Vec::new();
    for node in finished.into_iter().rev() {
        let mut group = visit_from(node, &sources, &mut is_grouped);
        if !group.is_empty() {
            group.sort_unstable();
            groups.push(group);
        }
    }
    groups
}

pub fn visit_from(first: usize, targets: &[Vec<usize>], is_visited: &mut [bool]) -> Vec<usize> {
    let mut finished = Vec::new();
    let mut path = Vec::new();
    if !mem::replace(&mut is_visited[first], true) {
        path.push((first, targets[first].iter()));
    }
    while let Some((node, remaining)) = path.last_mut() {
        if let Some(target) = remaining.next() {
            if !mem::replace(&mut is_visited[*target], true) {
                path.push((*target, targets[*target].iter()));
            }
        } else {
            finished.push(*node);
            path.pop();
        }
    }
    finished
}

pub fn sources_of(targets: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut sources = vec![Vec::new(); targets.len()];
    for (node, targets_of_node) in targets.iter().enumerate() {
        for target in targets_of_node {
            sources[*target].push(node);
        }
    }
    sources
}
