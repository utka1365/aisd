/*use std::ptr::null;

struct Node{
    index: i32,
    value: i32,
    next: *mut Node
}

fn take_hash(num: i32, size: i32) -> usize{
    let hash: usize;
    if num >= 0{
        hash = (num % size) as usize;
    }
    else{
        hash = (size - (num.abs() % size)) as usize;
    }
    hash
}

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut diff : i32;
        let size : usize = nums.len();
        let mut table : Vec<*mut Node> = vec![null::<*mut Node>() as *mut Node; size];
        for i in 0..size {
            diff = target - nums[i];
            unsafe {
                let mut ptr : *mut Node = table[take_hash(diff, size as i32)];
                // если список не пуст
                while ptr != null::<*mut Node>() as *mut Node{
                    if (*ptr).value == diff {
                        return vec![i as i32, (*ptr).index];
                    }
                    ptr = (*ptr).next;
                }
                let mut new_node = Node{index: i as i32, value: nums[i], next: null::<*mut Node>() as *mut Node};
                println!("{}, {}", new_node.index, new_node.value);
                table[take_hash(nums[i], size as i32)] = &mut new_node;
            }
        }
        panic!("nums not found");
    }
}*/
/*
use dijkstra;

fn main(){
    let edge12 = dijkstra::GraphNode { nd_number: 2, path: 5 };
    let edge14 = dijkstra::GraphNode { nd_number: 4, path: 6 };
    let edge15 = dijkstra::GraphNode { nd_number: 5, path: 8 };
    let edge23 = dijkstra::GraphNode { nd_number: 3, path: 6 };
    let edge24 = dijkstra::GraphNode { nd_number: 4, path: 3 };
    let edge34 = dijkstra::GraphNode { nd_number: 4, path: 6 };
    let edge45 = dijkstra::GraphNode {nd_number: 5, path: 4};
    let edge46 = dijkstra::GraphNode{nd_number: 6, path: 2};
    let edge67 = dijkstra::GraphNode{nd_number: 7, path: 3};
    let edge75 = dijkstra::GraphNode{nd_number: 5, path: 5};

    let adj_matr: Vec<Vec<dijkstra::GraphNode>> = vec![vec![edge12, edge14, edge15],
                                             vec![edge23, edge24],
                                             vec![edge34],
                                             vec![edge45, edge46],
                                             vec![edge67],
                                             vec![edge75]];
    let gr = dijkstra::Graph::new(7, 10, &adj_matr);
    dijkstra::dijkstra(&gr, 1);
}*/