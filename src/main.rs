mod backpack;
use backpack::backpack::*;

fn main() {
    // backpack problem
    let item1 = Item{
        weight: 5,
        cost: 3
    };
    let item2 = Item{
        weight: 10,
        cost: 5
    };
    let item3 = Item{
        weight: 6,
        cost: 4
    };
    let item4 = Item{
        weight: 5,
        cost: 2
    };
    let items = vec![item1, item2, item3, item4];
    println!("{}", backpack(14, &items));
}