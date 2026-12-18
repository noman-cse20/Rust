struct GroceryItem{
    stock:i32,
    price:f64,
}
fn main(){
let cereal=GroceryItem{
    stock:10,
    price:10.99,
};
println!("Stock have:{:?} ",cereal.stock);
println!("Stock have:{:?} ",cereal.price);
}