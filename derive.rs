#[derive(Debug)]
enum Position {
    Manager,
    Supervisor,
    Worker,
}
#[derive(Debug)]
struct Employee {
    position: Position,
    work_hour: i64,
}
fn main() {
    let me = Employee {
        position: Position::Worker,
        work_hour: 50,
    };
    println!("{:?}",me);
}
