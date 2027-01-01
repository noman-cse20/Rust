enum Position {
    Manager,
    Supervisor,
    Worker,
}
struct Employee {
    position: Position,
    work_hour: i64,
}
fn main() {
    let me = Employee {
        position: Position::Worker,
        work_hour: 50,
    };
    match me.position {
        Position::Manager => println!("Manager"),
        Position::Supervisor => println!("Supervisor"),
        Position::Worker => println!("Worker"),
    };
    println!("Work Hour:{:?}", me.work_hour);
}
