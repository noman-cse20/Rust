struct Temperature {
    degrees_f: f64,
}
impl Temperature {
    fn display_temp(&self) {
        println!("Degrees of F: {:?}", self.degrees_f);
    }
}
fn main() {
    let hot = Temperature { degrees_f: 99.0 };
    hot.display_temp();
}