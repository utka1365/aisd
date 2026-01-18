use std::collections::{HashMap, HashSet};

impl Solution {
    pub fn min_jumps(arr: Vec<i32>) -> i32{
        let mut set: HashSet<usize> = HashSet::new();
        let mut cnt: i32 = 0;
        let mut layer: Vec<usize> = Vec::new();
        layer.push(0);
        set.insert(0);

        'main: loop{
            let mut next: Vec<usize> = Vec::new();

            for i in &layer{
                if *i == arr.len()-1{
                    break 'main;
                }
                if *i > 0 &&
                    !set.contains(&(i-1)){
                    next.push(*i-1);
                    set.insert(*i-1);
                }
                if !set.contains(&(i+1)){
                    next.push(*i+1);
                    set.insert(*i+1);
                }
               for j in *i+1..arr.len(){
                    if arr[*i] == arr[j]{
                        if set.contains(&j){
                            break;
                        }
                        set.insert(j);
                        next.push(j);
                    }
                }
            }
            cnt += 1;
            layer = next;
        }
        cnt
    }
}