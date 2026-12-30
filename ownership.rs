struct Book{
    pages:i32,
    rating:i32
}
fn display_page_count(book:&Book){
    println!("Pages:{:?}",book.pages);
}
fn page_rating(book:&Book){
    println!("rating: {:?}",book.rating);
}
fn main(){
let book=Book{
    pages:12,
    rating:5
};
display_page_count(&book);
page_rating(&book);
}