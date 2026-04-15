fn main() {
    let mut data = vec![
        ("Juan", 20),
        ("Ana", 18),
        ("Pedro", 20),
        ("Luis", 18),
    ];

    // Ordenar por edad (estable) y mantener el orden original para edades iguales
    //los parematro a y b son tuplas, el .1 accede al segundo elemento de la tupla que es la edad
    data.sort_by(|a, b| a.1.cmp(&b.1));

    println!("{:?}", data);
}