impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let mut res: Vec<i32> = vec![1; nums.len()];
        let mut prod: i32 = nums[0];
        for i in 1..nums.len(){
            res[i] *= prod;
            prod *= nums[i];
        }
        prod = nums[nums.len()-1];
        for i in (0..nums.len()-1).rev(){
            res[i] *= prod;
            prod *= nums[i];
        }
        res
    }
}