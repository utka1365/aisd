pub mod backtracking{
    // point is current position in maze
    // matr is maze, where every cell is 0, 1, or 2
    // 0 means that this cell is passage
    // 1 means that this cell is wall
    // 2 means that this cell is visited
    pub fn maze(point: (usize, usize), matr: &mut Vec<Vec<i8>>) -> bool{
        println!("{point:?}");
        let mut is_exit: bool;
        if matr[point.0][point.1] == 1 ||
            matr[point.0][point.1] == 2{
            return false;
        }
        let n: usize = matr.len() - 1;
        let m: usize = matr[0].len() - 1;
        match point{
            (0, _) => is_exit = true,
            (_, 0) => is_exit = true,
            (x, _) if x == n => is_exit = true,
            (_, y) if y == m => is_exit = true,
            _ => is_exit = false,
        }
        let y_bias: Vec<Vec<i32>> = vec![
            vec![1, 0, -1],
            vec![1, -1],
            vec![1, 0, -1]
        ];
        let x_bias: Vec<i32> = vec![1, 0, -1];
        matr[point.0][point.1] = 2;
        'main_cycle: for i in 0..x_bias.len() {
            for j in 0..y_bias[i].len() {
                let new_y: i32 = point.1 as i32 + y_bias[i][j];
                let new_x: i32 = point.0 as i32 + x_bias[i];
                if new_y >= 0 && new_y <= m as i32 &&
                   new_x >= 0 && new_x <= n as i32{
                    if maze((new_x as usize, new_y as usize), matr){
                        is_exit = true;
                        break 'main_cycle;
                    }
                }
            }
        }
        is_exit
    }
}