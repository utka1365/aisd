impl Solution {
    pub fn min_operations(nums: Vec<i32>) -> i32 {
        let mut cnt: i32 = nums.len();
        let mut curr_min: i32 = nums[0];
        for i in 1..nums.len(){
            if curr_min == 0{ continue; }
            if nums[i] == curr_min{ cnt -= 1; }
            if nums[i] < curr_min {
                curr_min = nums[i];
            }
        }
        cnt
    }
}