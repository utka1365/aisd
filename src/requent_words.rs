use std::collections::HashMap;

#[derive(Clone)]
struct Node{
    str: String,
    cnt: i32
}

struct Heap{
    heap: Vec<Node>,
    size: usize,
    ind: HashMap<String, usize>
}

impl Heap{
    fn new() -> Heap{
        Heap{heap: Vec::new(), size: 0, ind: HashMap::new()}
    }

    fn up(&mut self, mut i: usize){
        if i < 0 || i >= self.size{
            panic!("Некорректный индекс");
        }
        while i > 0 && self.heap[i].cnt > self.heap[i/2].cnt{
            self.ind.entry(self.heap[i].str.clone()).and_modify(|index| *index=i/2);
            self.ind.entry(self.heap[i/2].str.clone()).and_modify(|index| *index=i);
            self.heap.swap(i, i/2);
            i = i/2;
        }
        while i > 0 && self.heap[i].cnt == self.heap[i/2].cnt{
            if self.heap[i].str < self.heap[i/2].str {
                self.ind.entry(self.heap[i].str.clone()).and_modify(|index| *index=i/2);
                self.ind.entry(self.heap[i/2].str.clone()).and_modify(|index| *index=i);
                self.heap.swap(i, i/2);
                i /= 2;
            }
            else{
                break;
            }
        }
    }

    fn down(&mut self, mut i: usize){
        while i < self.size{
            let mut larg: usize = i;
            if 2*i < self.size && self.heap[larg].cnt < self.heap[2*larg].cnt{
                self.ind.entry(self.heap[larg].str.clone()).and_modify(|index| *index=2*larg);
                self.ind.entry(self.heap[2*larg].str.clone()).and_modify(|index| *index=larg);
                self.heap.swap(larg, 2*larg);
                larg = 2*larg;
            }
            else if 2*i+1 < self.size && self.heap[larg].cnt < self.heap[2*larg+1].cnt{
                self.ind.entry(self.heap[larg].str.clone()).and_modify(|index| *index=2*larg+1);
                self.ind.entry(self.heap[2*larg+1].str.clone()).and_modify(|index| *index=larg);
                self.heap.swap(larg, 2*larg+1);
                larg = 2*larg+1;
            }
            else if 2*i < self.size && self.heap[larg].cnt == self.heap[2*larg].cnt &&
                self.heap[larg].str > self.heap[2*larg].str{
                self.ind.entry(self.heap[larg].str.clone()).and_modify(|index| *index=2*larg);
                self.ind.entry(self.heap[2*larg].str.clone()).and_modify(|index| *index=larg);
                self.heap.swap(larg, 2*larg);
                larg = 2*larg;
            }
            else if 2*i+1 < self.size && self.heap[larg].cnt == self.heap[2*larg+1].cnt &&
                self.heap[larg].str > self.heap[2*larg+1].str{
                self.ind.entry(self.heap[larg].str.clone()).and_modify(|index| *index=2*larg+1);
                self.ind.entry(self.heap[2*larg+1].str.clone()).and_modify(|index| *index=larg);
                self.heap.swap(larg, 2*larg+1);
                larg = 2*larg+1;
            }
            if i == larg {
                break;
            }
            i = larg;
        }
    }

    fn add(&mut self, str: &String){
        self.heap.push(Node{str: str.clone(), cnt: 1});
        self.ind.insert(str.to_string(), 1);
        self.size += 1;
        self.up(self.size-1);
    }

    fn pop(&mut self) -> Node{
        if self.size == 0{
            panic!("Куча пуста");
        }
        self.size -= 1;
        self.heap.swap(0, self.size);
        let temp: Node = self.heap.pop().expect("Ошибка!");
        self.ind.remove(&temp.str);
        self.down(0);
        temp
    }

    fn change(&mut self, i: usize){
        self.heap[i].cnt += 1;
        self.up(i);
    }
}

pub fn freq(words: Vec<String>, k: i32) -> Vec<String> {
    let mut heap: Heap = Heap::new();
    let mut res: Vec<String> = Vec::new();
    for word in words{
        let mut index: Option<&usize> = heap.ind.get(&word);
        if index != Option::None{
            heap.change(*index.unwrap());
        }
        else{
            heap.add(&word);
        }
    }
    for i in 0..k{
        res.push(heap.pop().str);
    }
    res
}