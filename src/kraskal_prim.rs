use std::fmt;
use std::collections::HashSet;
use min_heap::MinHeap;

#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct Edge {
    weight: i32,
    vert1: usize,
    vert2: usize
}
impl Edge{
    pub fn new(weight: i32, vert1: usize, vert2: usize) -> Edge{
        Edge{weight, vert1, vert2}
    }
}
impl fmt::Debug for Edge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("")
            .field("", &self.vert1)
            .field("", &self.vert2)
            .finish()
    }
}
#[derive(Debug)]
pub struct Graph {
    vertices: Vec<usize>,
    edges: Vec<Edge>
}

impl Graph {
    pub fn new(vertices: Vec<usize>, edges: Vec<Edge>) -> Graph {
        Graph { vertices, edges}
    }
    pub fn take_cnt_of_edges(&self) -> usize{
        self.edges.len()
    }
}

pub fn kraskal(gr: &Graph) -> Result<Graph, String> {
    let mut sets: Vec<HashSet<usize>> = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();
    for vert in &gr.vertices {
        let mut set: HashSet<usize> = HashSet::new();
        set.insert(*vert);
        sets.push(set);
    }
    let mut heap: MinHeap<&Edge> = MinHeap::new();
    for edge in &gr.edges {
        heap.push(edge);
    }
    while !heap.is_empty() && sets.len() > 1 {
        let edge = heap.pop().expect("heap pop failed");
        // find sets with vertices, which are connected by this edge
        let mut set1: usize = usize::max_value();
        let mut set2: usize = usize::max_value();
        for i in 0..sets.len() {
            if sets[i].contains(&edge.vert1) {
                set1 = i;
            }
            if sets[i].contains(&edge.vert2) {
                set2 = i;
            }
        }
        if set1 == usize::max_value() ||
            set2 == usize::max_value(){
            return Err("Error".to_string());
        }
        if sets[set1].intersection(&sets[set2]).collect::<Vec<_>>().is_empty() {
            edges.push(edge.clone());
            // union of sets
            let mut temp_set: HashSet<usize> = HashSet::new();
            for vert in &sets[set1]{
                temp_set.insert(*vert);
            }
            for vert in &sets[set2]{
                temp_set.insert(*vert);
            }
            sets[set1] = temp_set;
            //
            sets.remove(set2);
        }
    }
    if sets.len() > 1{
        return Err("Error".to_string());
    }
    let mut vertices: Vec<usize> = Vec::new();
    for vert in &sets[0]{
        vertices.push(*vert);
    }
    Ok(Graph{vertices, edges})
}

pub fn prim(gr: &Graph) -> Result<Graph, String>{
    let mut skeleton: HashSet<usize> = HashSet::new();
    let mut edges: Vec<Edge> = Vec::new();
    skeleton.insert(gr.vertices[0]);
    let mut heap: MinHeap<&Edge> = MinHeap::new();
    while skeleton.len() != gr.vertices.len(){
        for edge in gr.edges.iter() {
            // edges, which can extend our graph
            if (skeleton.contains(&edge.vert1) &&
               !skeleton.contains(&edge.vert2)) ||
               (skeleton.contains(&edge.vert1) &&
               !skeleton.contains(&edge.vert2)) {
                heap.push(edge);
            }
        }
        let min_edge: &Edge = match heap.pop(){
            Some(edge) => edge,
            None => return Err("Error".to_string()) };
        // if edge connects vertices, which are connected yet
        if skeleton.contains(&min_edge.vert1) &&
           skeleton.contains(&min_edge.vert2){
            continue;
        }
        skeleton.insert(min_edge.vert1);
        skeleton.insert(min_edge.vert2);
        edges.push(min_edge.clone());
    }
    Ok(Graph{vertices: skeleton.into_iter().collect::<Vec<usize>>(), edges})
}