struct Test {
    scores: i32,
}
fn main() {
    let my_scores = vec![
        Test { scores: 90 },
        Test { scores: 80 },
        Test { scores: 99 },
        Test { scores: 92 },
    ];
    for num in my_scores {
        println!("Scores:{:?}", num.scores);
    }
}
