impl Solution {
    pub fn close_strings(word1: String, word2: String) -> bool {
        let mut chars: Vec<i32> = vec![0; 26];
        for c in word1.chars(){
            chars[c as usize - 'a' as usize] += 1;
        }
        for c in word2.chars(){
            chars[c as usize - 'a' as usize] -= 1;
        }
        'main: for i in 0..26{
            if chars[i] == 0{ continue; }
            for j in i+1..26{
                if chars[j] == -chars[i]{
                    chars[i] = 0;
                    chars[j] = 0;
                    continue 'main;
                }
            }
            return false;
        }
        true
    }
}