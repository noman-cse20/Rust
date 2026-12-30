struct Temperature {
    degrees_f: f64
}
impl Temperature {
    fn freezing ()->Self{
        Self {
            degrees_f:32.0
        }
    }
    fn boiling () -> Self{
        Self { degrees_f: 122.5 }
    }
    fn display_temp(&self) {
        println!("Degrees of F: {:?}", self.degrees_f);
    }
}
fn main() {
    let hot = Temperature { degrees_f: 99.0 };
    hot.display_temp();
    let cold=Temperature::freezing();
    cold.display_temp();
    let boiling=Temperature::boiling();
    boiling.display_temp();
    cold.display_temp();
    cold.display_temp();//we can called the fn multiple time cause &self borrow have
}