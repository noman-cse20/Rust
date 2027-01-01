struct Customer{
    age:Option<i32>,
    email:String,
}
fn main(){
let mark=Customer{
    age:Some(20),
    email:String::from ("john@gmail.com"),
};
let bechy=Customer{
    age:None,
    email:"bechy@email.com".to_owned(),
};
match bechy.age {
    Some(age) => println!("Customer is: {:?} years old",age),
    None => println!("Customer age not provided"),
};
}