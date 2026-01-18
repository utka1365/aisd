pub mod hash_table{
    // узел таблицы
    struct Node{
        values: Vec<i32>
    }

    // хеш-таблица
    struct Table{
        size: usize,
        tbl: Vec<Node>,
        cnt_elems: usize
    }

    // взятие хеша от строки
    fn pol_hash(str: &String) -> usize{
        let chars: Vec<char> = str.chars().collect();
        let mut hash: i32 = chars[0] as i32;
        let p: i32 = 13;
        for i in 1..str.len(){
            hash = hash * p + chars[i] as i32;
        }
        hash as usize
    }

    // реализация функции для копирования узла таблицы
    impl Clone for Node{
        fn clone(&self) -> Self{
            Self{values: self.values.clone()}
        }
    }

    // реализация методов хеш-таблицы
    impl Table{
        // создание нового узла
        fn new(size: usize) -> Table{
            Table{size, tbl: vec![Node{values: vec![]}; size], cnt_elems: 0}
        }

        // добавление нового узла
        fn add(&mut self, key: &String, value: i32){
            self.tbl[pol_hash(key) % self.size].values.push(value);
            self.cnt_elems += 1;
        }

        // поиск существующего узла
        fn search(&self, key: &String) -> Option<Node>{
            let nd: Node = self.tbl[pol_hash(key) % self.size].clone();
            Option::from(nd)
        }

        // удаление узла
        fn remove(&mut self, key: &String){
            self.tbl[pol_hash(key) & self.size] = Node{values: vec![]};
        }
    }
}