enum Discount{
    Parcent (i32),
    Flat (i32),
}
struct Ticket{
    event:String,
    price:i32,
}
fn main(){
let n=3;
match n {
    3 => println!("Three"),
    // _ => println!("{:?}",n), //normal match
    other => println!("{:?}",other),//advance match,easy to understand
};
}