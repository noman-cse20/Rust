// Topic: Advanced match
//
// Requirements:
// * Print out a list of tickets and their information for an event
// * Tickets can be Backstage, Vip, and Standard
// * Backstage and Vip tickets include the ticket holder's name
// * All tickets include the price
//
// Notes:
// * Use an enum for the tickets with data associated with each variant
// * Create one of each ticket and place into a vector
// * Use a match expression while iterating the vector to print the ticket info

// * Use an enum for the tickets with data associated with each variant
enum Ticket {
    // * Tickets can be Backstage, Vip, and Standard
    // * Backstage and Vip tickets include the ticket holder's name
    // * All tickets include the price
    Backstage(String, f64),
    Standard(f64),
    Vip(String, f64),
}
fn main() {
    // * Create one of each ticket and place into a vector
    let tickets = vec![
        Ticket::Backstage("John".to_owned(), 60.0),
        Ticket::Standard(50.0),
        Ticket::Vip("Kattie".to_owned(), 80.6),
    ];
    // * Use a match expression while iterating the vector to print the ticket info
    for ticket in tickets {
        match ticket {
            Ticket::Backstage(holder, price) => {
                println!(
                    "Backstage Ticket Holder Name: {:?},Price: {:?}",
                    holder, price
                )
            }
            Ticket::Standard(price) => println!("Standard Ticket Price: {:?}", price),
            Ticket::Vip(holder, price) => {
                println!("Vip Holder Name: {:?} ,Price: {:?}", holder, price)
            }
        };
    }
}
