impl Solution {
    pub fn num_islands(grid: Vec<Vec<char>>) -> i32 {
        let mut count = 0;
        let m: usize = grid.len();
        let n = grid[0].len();
        let x_bias: Vec<i16> = vec![-1, 1, 0, 0];
        let y_bias: Vec<i16> = vec![0, 0, -1, 1];
        let mut matr: Vec<Vec<bool>> = vec![
            vec![false; n]; m
        ];
        for i in 0..m {
            for j in 0..n {
                if matr[i][j] ||
                    grid[i][j] == '0' { continue;}
                count += 1;
                let mut st: Vec<(usize, usize)> = Vec::new();
                st.push((i, j));
                matr[i][j] = true;
                while !st.is_empty() {
                    let (old_x, old_y) = st.pop().unwrap();
                    for k in 0..4 {
                        let x: i16 = old_x as i16 + x_bias[k];
                        let y: i16 = old_y as i16 + y_bias[k];
                        if x < 0 || x >= m as i16 ||
                            y < 0 || y >= n as i16 { continue; }
                        if !matr[x as usize][y as usize] &&
                            grid[x as usize][y as usize] == '1' {
                            st.push((x as usize, y as usize));
                            matr[x as usize][y as usize] = true;
                        }
                    }
                }
            }
        }
        count
    }
}