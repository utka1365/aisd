use std::collections::HashMap;

impl Solution {
    pub fn int_to_roman(num: i32) -> String {
        let mut roman = String::new();
        let mut digit: i32 = 1000;
        let mut rom_digs: HashMap<i32, &str> = HashMap::from([
            (1000, "M"),
            (900, "CM"),
            (500, "D"),
            (400, "CD"),
            (100, "C"),
            (90, "XC"),
            (50, "L"),
            (40, "XL"),
            (10, "X"),
            (9, "IX"),
            (5, "V"),
            (4, "IV"),
            (1, "I"),
        ]);
        while digit > 0{
            let div = num / digit;
            if div == 4 || div == 9{
                roman += rom_digs[&(div*digit)];
            }
            else{
                for i in 0..div{
                    roman += rom_digs[&digit];
                }
            }
        }
        roman
    }
}