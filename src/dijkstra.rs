pub mod dijkstra {
    use std::io::{Error, ErrorKind};

    // Node of BinaryHeap
    #[derive(Clone)] // language trait, don't look at it))0)
    #[derive(Debug)]
    pub struct GraphNode {
        nd_number: usize,
        path: i32
    }

    // input object
    pub struct Graph {
        cnt_vert: usize,
        cnt_edg: usize,
        adj_matr: Vec<Vec<GraphNode>>
    }

    // min_BinaryHeap
    pub struct BinaryHeap {
        quantity: usize,
        size: usize,
        heap: Vec<GraphNode>,
    }

    impl GraphNode {
        pub fn new(nd_number:usize, path: i32) -> GraphNode{
            GraphNode {nd_number, path}
        }
    }

    impl Graph {
        pub fn new(cnt_vert: usize, cnt_edg: usize, adj_matr: &Vec<Vec<GraphNode>>) -> Graph {
            Graph { cnt_vert, cnt_edg, adj_matr: adj_matr.clone() }
        }
    }

    // implemetations for min_BinaryHeap
    impl BinaryHeap {
        pub fn new(size: usize) -> BinaryHeap {
            BinaryHeap { quantity: 0, size, heap: Vec::new() }
        }

        fn heapify_up(&mut self, mut i: usize){
            if i > self.quantity{
                panic!("Обращение к несуществующему элементу");
            }
            while i > 0{
                if self.heap[i].path < self.heap[i/2].path{
                    self.heap.swap(i, i/2);
                }
                else{
                    break;
                }
                i /= 2;
            }
        }

        pub fn heapify_down(&mut self, mut i: usize) {
            if i > self.quantity {
                panic!("Обращение к несуществующему элементу");
            }
            let mut smallest: usize;
            let mut left: usize;
            let mut right: usize;
            while i < self.quantity {
                smallest = i;
                if i == 0 {
                    left = 1;
                    right = 2;
                }
                else {
                    left = 2 * i;
                    right = 2 * i + 1;
                }
                if left < self.quantity &&
                    self.heap[smallest].path > self.heap[left].path {
                    smallest = left;
                } else if right < self.quantity &&
                    self.heap[smallest].path > self.heap[right].path {
                    smallest = right;
                }
                if smallest != i {
                    self.heap.swap(i, smallest);
                    i = smallest;
                } else {
                    break;
                }
            }
        }

        pub fn add(&mut self, nd_number: usize, path: i32) {
            if self.quantity == self.size {
                panic!("Куча переполнена");
            }
            self.heap.push(GraphNode::new(nd_number, path));
            self.heapify_up(self.quantity);
            self.quantity += 1;
        }

        pub fn get_min(&self) -> Result<&GraphNode, Error> {
            match self.quantity {
                0 => Err(Error::new(ErrorKind::Other, "Куча пуста")),
                _ => Ok(&self.heap[0])
            }
        }

        pub fn remove_min(&mut self) -> Result<GraphNode, Error> {
            match self.quantity {
                0 => Err(Error::new(ErrorKind::Other, "Куча пуста")),
                _ => {
                    let res: GraphNode = self.heap[0].clone();
                    self.quantity -= 1;
                    self.heap.swap(0, self.quantity);
                    self.heap.remove(self.quantity);
                    self.heapify_down(0);
                    Ok(res)
                }
            }
        }

        pub fn decrease_key(&mut self, new_key: i32, i: usize) {
            if i >= self.quantity {
                panic!("Обращение к несуществующему элементу");
            }
            if self.heap[i].path <= new_key {
                return;
            }
            self.heap[i].path = new_key;
            self.heapify_up(i);
        }
    }

    pub fn dijkstra(gr: &Graph, start: usize) {
        if start <= 0 {
            panic!("Некорректный номер вершины");
        }
        let mut heap: BinaryHeap = BinaryHeap::new(gr.cnt_vert);
        let mut len_of_paths: Vec<i32> = vec![i32::max_value(); gr.cnt_vert];
        let mut paths: Vec<Vec<usize>> = vec![vec![]; gr.cnt_vert];
        let mut curr_path: Vec<usize> = vec![];
        heap.add(start, 0);
        len_of_paths[start-1] = 0;
        while !heap.heap.is_empty(){
            let mut curr_vert = heap.remove_min().expect("Что-то пошло не так...");
            if curr_vert.path > len_of_paths[curr_vert.nd_number-1] {
                continue;
            }
            curr_path.push(curr_vert.nd_number);
            for vertex in (&gr.adj_matr[curr_vert.nd_number-1]).into_iter(){
                if curr_vert.path + vertex.path < len_of_paths[vertex.nd_number-1]{
                    paths[vertex.nd_number-1] = curr_path.clone();
                    len_of_paths[vertex.nd_number-1] = curr_vert.path + vertex.path;
                    heap.add(vertex.nd_number, curr_vert.path +vertex.path);
                }
            }
        }
        println!("{:?}", len_of_paths);
        println!("{:?}", paths);
    }
}