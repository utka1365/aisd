impl Solution {
    pub fn convert(s: String, num_rows: i32) -> String {
        if num_rows == 1{
            return s;
        }
        let chars: Vec<char> = s.chars().collect();
        let mut lines: Vec<String> = vec!["".to_string(); num_rows as usize];
        for i in 0..chars.len(){
            let remain: usize = i % (2*num_rows - 2) as usize;
            if remain >= num_rows as usize{
                lines[(2*num_rows) as usize - remain - 2].push(chars[i]);
            }
            else{
                lines[remain].push(chars[i]);
            }
        }
        let mut res: String = "".to_string();
        for line in lines{
            res += line.as_str();
        }
        res
    }
}