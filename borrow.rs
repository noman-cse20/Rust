enum Light{
    Bright,
    Dull,
}
fn display_light(light:&Light){
    match light{
        Light::Bright => println!("Bright"),
        Light::Dull => println!("Dull"),
    };
}
fn main(){
let light=Light::Dull;
let bright=Light::Bright;
display_light(&light);
display_light(&bright);
display_light(&light);
}