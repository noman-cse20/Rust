fn add(a:i32,b:i32)->i32{
    a+b
}
fn sub(a:i32,b:i32)->i32{
    a-b
}
fn mul(a:i32,b:i32)->i32{
    a*b
}
fn div(a:i32,b:i32)->i32{
    a/b
}
fn rem(a:i32,b:i32)->i32{
    a%b
}
fn main(){
    let five=add(3,2);
    let ten=sub(15,5);
    let twenty=mul(4,5);
    let four=div(20,5);
    let two=rem(20,3);

    print!("{:?} {:?} {:?} {:?} {:?}",five,ten,twenty,four,two);
}