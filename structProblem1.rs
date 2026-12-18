struct ShippingBox{
width:i32,
depth:i32,
height:i32,
}
fn main (){
let my_box=ShippingBox{
    width:2,
    depth:3,
    height:5,
};

let tall =my_box.height;
println!("The box is {:?} units tall",tall);
}