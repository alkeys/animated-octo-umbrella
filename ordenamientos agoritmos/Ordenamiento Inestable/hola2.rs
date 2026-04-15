fn main() {
    let mut data = vec![
        ("Juan", 20),
        ("Ana", 18),
        ("Pedro", 20),
        ("Luis", 18),
    ];

    data.sort_unstable_by(|a, b| a.1.cmp(&b.1));

    println!("{:?}", data);
}