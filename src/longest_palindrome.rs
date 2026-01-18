impl Solution {
    pub fn longest_palindrome(s: String) -> String {

        let chars = s.chars().into_iter().collect::<Vec<char>>();
        let mut res: String = "".to_string();
        for i in 0..chars.len() {
            'second: for j in i+1..chars.len() {
                let mut l: usize = i;
                let mut r: usize = j;
                while l < r{
                    if chars[l] != chars[r] {continue 'second; }
                    l += 1;
                    r -= 1;
                }
                if j-i > res.len(){
                    res = "".to_string();
                    for k in i..=j{
                        res.push(chars[k]);
                    }
                }
            }
        }
        res
    }
}