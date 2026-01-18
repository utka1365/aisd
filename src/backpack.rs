pub mod backpack {
    pub struct Item {
        pub weight: usize,
        pub cost: i32,
    }

    pub fn backpack(max_weight: usize, items: &Vec<Item>) -> i32 {
        let mut costs: Vec<i32> = vec![0; max_weight];
        for item in items {
            for i in (1..=max_weight).rev() {
                if i + item.weight <= max_weight &&
                    costs[i - 1] + item.cost > costs[i + item.weight - 1] {
                    costs[i + item.weight - 1] = costs[i] + item.cost;
                }
            }
        }
        costs[max_weight-1]
    }
}