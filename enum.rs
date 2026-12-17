enum Direction {
    Up,
    Down,
    Left,
    Right
}

fn which_way(go:Direction){
match go{
    Direction::Up => println!("up"),
    Direction::Down => println!("down"),
    Direction::Left => println!("left"),
    Direction::Right => println!("right"),
}
}
fn main(){
    which_way(Direction::Right);
}