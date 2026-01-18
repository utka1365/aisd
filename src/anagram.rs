impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let cp_vec: Vec<String> = strs.clone();
        let mut res: Vec<Vec<String>> = Vec::new();
        let mut temp: String = "".to_string();
        for str in &strs{
            str = str.chars().sorted().collect::<String>();
        }
        for i in 0..strs.len(){
            if strs[i] != temp{
                (&mut res).push(Vec::new());
                temp = strs[i];
            }
            res.last().push(cp_vec[i]);
        }
        res
    }
}