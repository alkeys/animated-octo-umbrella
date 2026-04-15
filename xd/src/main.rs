use serde::Deserialize;
use std::{collections::BTreeMap, fs};

#[derive(Debug, Deserialize, Clone)]
struct Respuesta {
    results: Vec<Person>,
}

#[derive(Debug, Deserialize, Clone)]
struct Person {
    gender: String,
    name: Name,
    location: Location,
    email: String,
    login: Login,
    phone: String,
    nat: String,
}

#[derive(Debug, Deserialize, Clone)]
struct Name {
    title: String,
    first: String,
    last: String,
}

#[derive(Debug, Deserialize, Clone)]
struct Location {
    street: Street,
    city: String,
    state: String,
    country: String,
    postcode: i32,
}

#[derive(Debug, Deserialize, Clone)]
struct Street {
    number: i32,
    name: String,
}

#[derive(Debug, Deserialize, Clone)]
struct Login {
    uuid: String,
    username: String,
    password: String,
    salt: String,
    md5: String,
    sha1: String,
    sha256: String,
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let contenido = fs::read_to_string("data.json")?;
    let datos: Respuesta = serde_json::from_str(&contenido)?;
    let mut personasmap: BTreeMap<i32, Person> = BTreeMap::new();

    let mut contador=0; 
    for persona in datos.results {
        personasmap.insert(contador, persona);
        contador += 1;
    }
    
    print!("el nombre de la persona es  : {}", personasmap.get(&0).unwrap().name.first);

    Ok(())

}
