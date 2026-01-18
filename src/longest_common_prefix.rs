impl Solution {
    pub fn longest_common_prefix(strs: Vec<String>) -> String {
        let mut prefix = strs[0].chars().collect::<Vec<char>>();
        for i in 1..strs.len(){
            if prefix.len() == 0{ break; }
            let chars = strs[i].chars().collect::<Vec<char>>();
            let mut new_prefix: Vec<char> = Vec::new();
            let mut j: usize = 0;
            while j < chars.len() && j < prefix.len(){
                if chars[j] == prefix[j]{
                    new_prefix.push(chars[j]);
                }
                else{ break; }
            }
            prefix = new_prefix;
        }
        prefix.into_iter().collect::<String>()
    }
}