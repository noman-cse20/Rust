// Topic: Organizing similar data using structs
// Requirements:
// * Print the flavor of a drink and it's fluid ounces
// Notes:
// * Use an enum to create different flavors of drinks
// * Use a struct to store drink flavor and fluid ounce information
// * Use a function to print out the drink flavor and ounces
// * Use a match expression to print the drink flavor

// * Use an enum to create different flavors of drinks
enum Flavor{
    sparkling,
    sweet,
    fruity,
}
// * Use a struct to store drink flavor and fluid ounce information
struct Drink{
    flavor:Flavor,
    fluid_oz:f64,
}
// * Use a function to print out the drink flavor and ounces
fn print_drink(drink:Drink){
    // * Use a match expression to print the drink flavor
    match drink.flavor{
        Flavor::sparkling => println!("Flavor:sparkling"),
        Flavor::sweet => println!("Flavor:sweet"),
        Flavor::fruity => println!("Flavor:fruity"),
    }
    println!("fluid_oz: {:?} ",drink.fluid_oz);
}
fn main(){
    let sweet=Drink{
        flavor:Flavor::sweet,
        fluid_oz:20.3,
    };
    print_drink(sweet);
    let fruity=Drink{
        flavor:Flavor::fruity,
        fluid_oz:21.4,
    };
    print_drink(fruity);
}