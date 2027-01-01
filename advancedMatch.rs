enum Discount {
    Parcent(i32),
    Flat(i32),
}
struct Ticket {
    event: String,
    price: i32,
}
fn main() {
    let n = 3;
    match n {
        3 => println!("Three"),
        // _ => println!("{:?}",n), //normal match
        other => println!("{:?}", other), //advance match,easy to understand
    };
    let flat = Discount::Flat(2);
    match flat {
        Discount::Flat(2) => println!("Flat 2"),
        Discount::Flat(amount) => println!("Flat discount of : {:?}", amount),
        _ => (), //ignore Parcent(i32),
    };
    let concert = Ticket {
        event: String::from("concert"),
        price: 60,
    };
    match concert {
        Ticket { event, price: 60 } => println!("event: {:?}", event),
        Ticket { price, .. } => println!("Price: {:?}", price),
    };
}
