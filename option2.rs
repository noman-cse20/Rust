struct GroceryItem{
    name:String,
    qty:i32,
}
fn find_quantity(name:&str) -> Option<i32> {
    let groceries = vec![
            GroceryItem {name:"Bananas".to_owned(), qty:4,},
            GroceryItem {name:"eggs".to_owned(), qty:12,},
            GroceryItem {name:"Breads".to_owned(), qty:34,},
            ];
            for item in groceries{
                if item.name==name{
                    return Some(item.qty);
                }
            }
            None
}

fn main(){
let result=find_quantity("eggs");
match result{
    Some(qty) => println!("Quantity: {:?}",qty),
    None => println!("Item not found!"),
};
}