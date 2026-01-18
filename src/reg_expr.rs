impl Solution {
    pub fn is_match(s: String, p: String) -> bool {
        let s: Vec<char> = s.chars().collect::<Vec<char>>();
        let p: Vec<char> = p.chars().collect::<Vec<char>>();
        let mut i: usize = 0;
        let mut j: usize = 0;
        while i < p.len() && j < s.len(){
            let ch = s[j];
            match p[i]{
                '.' => {
                    i += 1;
                    j += 1;
                }
                ch => {
                    i += 1;
                    j += 1;
                }
                '*' =>{
                    while j < s.len() && s[j] == p[i-1]{
                        j += 1;
                    }
                    i += 1;
                }
                _ => false
            }
        }
        if i < p.len() || j < s.len() {
            return false;
        }
        true
    }
}