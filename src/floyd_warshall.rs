pub mod floyd_warshall{
    const NOWAY: i32 = i32::max_value();
    pub fn floyd_warshall(adj_matr: &Vec<Vec<i32>>) -> (Vec<Vec<i32>>, Vec<Vec<Vec<usize>>>){
        let mut res: Vec<Vec<i32>> = adj_matr.clone();
        let mut paths: Vec<Vec<Vec<usize>>> = vec![vec![vec![]; adj_matr.len()]; adj_matr.len()];
        for i in 0..adj_matr.len(){
            for j in 0..adj_matr.len(){
                paths[i][j].push(i+1);
            }
        }
        // floyd_warshall algorithm
        for k in 0..res.len(){
            for i in 0..res.len(){
                for j in 0..res.len(){
                    if res[i][k] == NOWAY || res[k][j] == NOWAY{
                        continue;
                    }
                    if res[i][j] > res[i][k] + res[k][j]{
                        res[i][j] = res[i][k] + res[k][j];
                        paths[i][j].push(k+1);
                    }
                }
            }
        }
        // adding the last vertices to all paths
        for i in 0..res.len(){
            for j in 0..res.len(){
                if res[i][j] != NOWAY{
                    paths[i][j].push(j+1);
                }
            }
        }
        (res, paths)
    }
}