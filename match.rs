fn main(){
    let name="Alice";
    match name{
        "Alice"=>print!("Hello Alice!"),
        "Bob"=>print!("Hello Bob!"),
        "alice"=>print!("Hello alice!"),
        _=>print!("Hello stranger!"),
    }
}