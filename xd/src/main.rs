use serde::Deserialize;
use std::{collections::{BTreeMap, HashMap}, fs};

#[derive(Debug, Deserialize, Clone)]
struct ResultData {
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contenido = fs::read_to_string("data.json")?;
    let datos: ResultData = serde_json::from_str(&contenido)?;

    let mut personas_por_usuario: HashMap<String, Person> = HashMap::new();
    let mut personas_ordenadas: BTreeMap<String, Person> = BTreeMap::new();

    for personas in datos.results {
        let clave_usuario = personas.login.username.clone();
        let clave_orden = format!("{} {}", personas.name.last, personas.name.first);

        personas_por_usuario.insert(clave_usuario, personas.clone());
        personas_ordenadas.insert(clave_orden, personas);
    }

    println!("Personas cargadas: {}", personas_por_usuario.len());

    if let Some(persona) = personas_por_usuario.get("tinybear559") {
        println!("Encontrada por usuario: {} {} <{}>", persona.name.first, persona.name.last, persona.email);
    }

    for (clave, persona) in &personas_ordenadas {
        println!("{} -> {} {}", clave, persona.name.first, persona.name.last);
    }

    Ok(())
}
