fn print_many(msg: &str, count: i32) {}
#[derive(Debug)]//for access enum data
enum Mouse {
    LeftClick,
    RightClick,
    MiddleClick,
}
fn main() {
    let num: i32 = 15;
    let a: char = 'a';
    let left_click: Mouse = Mouse::LeftClick;
    println!("{:?} {:?} {:?}", num, a, left_click);
}
