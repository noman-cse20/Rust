// Topic: Implementing functionality with the impl keyword
//
// Requirements:
// * Print the characteristics of a shipping box
// * Must include dimensions, weight, and color
//
// Notes:
// * Use a struct to encapsulate the box characteristics
// * Use an enum for the box color
// * Implement functionality on the box struct to create a new box
// * Implement functionality on the box struct to print the characteristics

// * Use an enum for the box color
enum Color {
    Blue,
    Red,
    Green,
}
impl Color {
    fn print(&self) {
        match self {
            Color::Blue => println!("Blue"),
            Color::Red => println!("Red"),
            Color::Green => println!("Green"),
        }
    }
}
struct Dimensions {
    height: f64,
    depth: f64,
    width: f64,
}
impl Dimensions {
    fn print(&self) {
        println!("Height: {:?}", self.height);
        println!("Depth: {:?}", self.depth);
        println!("Width: {:?}", self.width);
    }
}
// * Use a struct to encapsulate the box characteristics
struct ShippingBox {
    // * Must include dimensions, weight, and color
    dimensions: Dimensions,
    weight: f64,
    color: Color,
}
// * Implement functionality on the box struct to create a new box
impl ShippingBox {
    fn new(dimensions: Dimensions, weight: f64, color: Color) -> Self {
        Self {
            dimensions,
            weight,
            color,
        }
    }
    fn print(&self) {
        self.dimensions.print();
        self.color.print();
        println!("Weight:{:?}", self.weight);
    }
}
fn main() {
    let box_dimension = Dimensions {
        height: 1.0,
        depth: 2.0,
        width: 3.0,
    };
    let small_box = ShippingBox::new(box_dimension, 5.0, Color::Red);
    small_box.print();
}
