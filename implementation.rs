struct Temperature{
    degrees_f:f64,
}
fn display_temp(temp:Temperature){
    println!("Degrees of F: {:?}",temp.degrees_f);
}
fn main(){
let hot=Temperature{
    degrees_f:99.0,
};
display_temp(hot);
}