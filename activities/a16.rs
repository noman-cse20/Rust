// Topic: Option
//
// Requirements:
// * Print out the details of a student's locker assignment
// * Lockers use numbers and are optional for students
//
// Notes:
// * Use a struct containing the student's name and locker assignment
// * The locker assignment should use an Option<i32>

// * Use a struct containing the student's name and locker assignment
struct Student{
    name:String,
    // * The locker assignment should use an Option<i32>
    locker:Option<i32>,
}
fn main() {
    let mary=Student{
        name:"Mary".to_owned(),
        locker:Some(30),
    };
    println!("Student Name: {:?}",mary.name);
    match mary.locker {
        Some(num) => println!("Locker Number: {:?}",num),
        None => println!("No locker assigned"),
    };
}
