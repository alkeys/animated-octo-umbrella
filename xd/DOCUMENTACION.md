# Documentación: Sistema de Carga y Búsqueda de Datos JSON

## Descripción General

Este programa Rust es un **sistema de carga, parseo e indexación de datos** desde un archivo JSON. Específicamente, carga datos de usuarios (nombre, email, usuario, etc.) y los almacena en dos estructuras de datos diferentes para permitir búsquedas rápidas y recorridos ordenados.

### Propósito Principal
- Cargar registros JSON desde `data.json`
- Indexar los datos por **usuario** (búsqueda rápida con HashMap)
- Indexar los datos por **nombre** ordenado alfabéticamente (con BTreeMap)
- Permitir búsquedas y recorridos eficientes

---

## Estructura de Datos

### `ResultData`
```rust
#[derive(Debug, Deserialize, Clone)]
struct ResultData {
    results: Vec<Person>,
}
```
**Propósito:** Contenedor raíz del JSON que envuelve el array de personas.
- `results`: Vector que contiene todas las personas parseadas del JSON

---

### `Person`
```rust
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
```
**Propósito:** Representa un usuario individual con sus datos básicos.

| Campo | Tipo | Descripción |
|-------|------|-------------|
| `gender` | String | Género (male, female) |
| `name` | Name | Estructura con nombre completo |
| `location` | Location | Estructura con datos de ubicación |
| `email` | String | Email del usuario |
| `login` | Login | Estructura con datos de autenticación |
| `phone` | String | Teléfono fijo |
| `nat` | String | Nacionalidad (ej: ES) |

---

### `Name`
```rust
#[derive(Debug, Deserialize, Clone)]
struct Name {
    title: String,      // "Mr", "Mrs", "Ms"
    first: String,      // Nombre de pila
    last: String,       // Apellido
}
```
**Propósito:** Desglosar el nombre en sus componentes para manejarlos por separado.

---

### `Location`
```rust
#[derive(Debug, Deserialize, Clone)]
struct Location {
    street: Street,
    city: String,
    state: String,
    country: String,
    postcode: i32,
}
```
**Propósito:** Información de ubicación geográfica del usuario.

---

### `Street`
```rust
#[derive(Debug, Deserialize, Clone)]
struct Street {
    number: i32,        // Número de calle
    name: String,       // Nombre de la calle
}
```
**Propósito:** Detalles específicos de la dirección.

---

### `Login`
```rust
#[derive(Debug, Deserialize, Clone)]
struct Login {
    uuid: String,       // Identificador único universal
    username: String,   // Nombre de usuario (ej: tinybear559)
    password: String,   // Contraseña
    salt: String,       // Salt para hash
    md5: String,        // Hash MD5
    sha1: String,       // Hash SHA1
    sha256: String,     // Hash SHA256
}
```
**Propósito:** Datos de autenticación y seguridad del usuario.

---

## Función `main()`

### Paso 1: Lectura del archivo JSON
```rust
let contenido = fs::read_to_string("data.json")?;
let datos: ResultData = serde_json::from_str(&contenido)?;
```
- Lee el archivo `data.json` como una cadena de texto
- Usa `serde_json::from_str()` para deserializar (convertir JSON → Rust structs)
- El operador `?` propaga errores si algo falla

---

### Paso 2: Creación de índices
```rust
let mut personas_por_usuario: HashMap<String, Person> = HashMap::new();
let mut personas_ordenadas: BTreeMap<String, Person> = BTreeMap::new();
```

#### **HashMap: Búsqueda por Usuario**
```
Clave: username (String)
Valor: Person (struct completo)

Ejemplo:
"tinybear559" → Person { name: "Roberto Aguilar", ... }
```
- **Ventaja:** Búsqueda O(1) - muy rápida
- **Caso de uso:** "Dame el usuario con username 'tinybear559'"

#### **BTreeMap: Recorrido Ordenado**
```
Clave: "last_name first_name" (String ordenado alfabéticamente)
Valor: Person (struct completo)

Ejemplo:
"Aguilar Roberto" → Person { name: "Roberto Aguilar", ... }
```
- **Ventaja:** Mantiene elementos ordenados automáticamente (O(log n) inserción)
- **Caso de uso:** Listar usuarios alfabéticamente por apellido

---

### Paso 3: Iteración y población de índices
```rust
for personas in datos.results {
    let clave_usuario = personas.login.username.clone();
    let clave_orden = format!("{} {}", personas.name.last, personas.name.first);

    personas_por_usuario.insert(clave_usuario, personas.clone());
    personas_ordenadas.insert(clave_orden, personas);
}
```
- Recorre cada persona del JSON
- Extrae el username para usar como clave en el HashMap
- Crea una clave ordenada (apellido + nombre) para el BTreeMap
- Inserta el mismo registro en ambas estructuras (se clona)

---

### Paso 4: Búsqueda por usuario
```rust
if let Some(persona) = personas_por_usuario.get("tinybear559") {
    println!("Encontrada por usuario: {} {} <{}>", 
             persona.name.first, persona.name.last, persona.email);
}
```
- Busca una persona específica por username en el HashMap
- Si existe (`Some`), imprime sus datos

**Salida esperada:**
```
Encontrada por usuario: Roberto Aguilar <roberto.aguilar@example.com>
```

---

### Paso 5: Recorrido ordenado
```rust
for (clave, persona) in &personas_ordenadas {
    println!("{} -> {} {}", clave, persona.name.first, persona.name.last);
}
```
- Itera sobre el BTreeMap (ya ordenado alfabéticamente por clave)
- Imprime cada persona en orden

**Salida esperada:**
```
Aguilar Roberto -> Roberto Aguilar
```

---

## Flujo Completo

```
┌─────────────────┐
│  data.json      │
│  (JSON raw)     │
└────────┬────────┘
         │
         ▼
┌─────────────────────────────┐
│ fs::read_to_string()        │
│ (Lee archivo)               │
└────────┬────────────────────┘
         │
         ▼
┌─────────────────────────────┐
│ serde_json::from_str()      │
│ (Deserializa JSON → Rust)   │
└────────┬────────────────────┘
         │
         ▼
┌─────────────────────────────┐
│ ResultData cargada          │
│ Vec<Person> completo        │
└────────┬────────────────────┘
         │
    ┌────┴────┐
    ▼         ▼
┌──────────┐  ┌──────────────┐
│ HashMap  │  │ BTreeMap     │
│ Búsqueda │  │ Ordenado     │
│ O(1)     │  │ O(log n)     │
└──────────┘  └──────────────┘
    │              │
    └──────┬───────┘
           ▼
    ┌─────────────────┐
    │ Salida: println │
    │ (Console)       │
    └─────────────────┘
```

---

## Dependencias (Cargo.toml)

```toml
[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

| Crate | Propósito |
|-------|-----------|
| `serde` | Serialización/deserialización genérica (de JSON a Rust structs) |
| `serde_json` | Soporte específico para formato JSON |

---

## Ejecución

```bash
cargo run
```

### Salida esperada:
```
Personas cargadas: 1
Encontrada por usuario: Roberto Aguilar <roberto.aguilar@example.com>
Aguilar Roberto -> Roberto Aguilar
```

---

## Casos de Uso Reales

### ✅ **Búsqueda rápida por username**
```rust
// El HashMap lo hace en O(1)
if let Some(usuario) = personas_por_usuario.get("tinybear559") {
    println!("Datos del usuario: {}", usuario.email);
}
```

### ✅ **Listar en orden alfabético**
```rust
// El BTreeMap ya está ordenado
for (nombre, persona) in &personas_ordenadas {
    println!("{}", nombre);  // Orden: A, B, C...
}
```

### ✅ **Iterar todas las personas sin duplicar**
```rust
for persona in &personas_por_usuario.values() {
    // Procesar cada persona
}
```

---

## Mejoras Futuras

1. **Agregar más índices:** 
   - Por email: `HashMap<String, Person>`
   - Por país: `HashMap<String, Vec<Person>>`

2. **Implementar árbol binario personalizado:**
   - En lugar de BTreeMap, crear un BST propio

3. **Búsqueda avanzada:**
   - Filtrar por rango de edad
   - Búsqueda por ciudad/país

4. **Serialización inversa:**
   - Exportar datos modificados de vuelta a JSON

---

## Notas Técnicas

- **`#[derive(Debug, Deserialize, Clone)]`**: Genera automáticamente traits para debugging, deserialización y clonación
- **`?` operator**: Propaga errores hacia arriba; si algo falla, devuelve el error
- **`Result<(), Box<dyn std::error::Error>>`**: El main puede retornar un error genérico
- **`clone()`**: Se usa porque se inserta la misma persona en dos estructuras
- **Lifetimes `&`**: Se usan referencias para evitar copias innecesarias al iterar

---

## Resumen

| Aspecto | Detalle |
|--------|---------|
| **Qué hace** | Carga JSON, deserializa a structs Rust, indexa datos |
| **Para qué** | Búsquedas rápidas y recorridos ordenados |
| **Entrada** | `data.json` con array de usuarios |
| **Salida** | Imprime búsquedas y listados ordenados |
| **Complejidad** | HashMap: O(1) búsqueda, BTreeMap: O(log n) inserción |
| **Lenguaje** | Rust con serde para JSON |
