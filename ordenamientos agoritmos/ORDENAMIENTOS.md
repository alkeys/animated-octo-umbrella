# Ordenamientos Estables vs Inestables

## 📌 Introducción

Un **algoritmo de ordenamiento** organiza elementos según un criterio. La diferencia clave entre **estable** e **inestable** es qué sucede cuando dos elementos tienen el **mismo valor clave**.

---

## 🔑 Conceptos Fundamentales

### Ordenamiento Estable
**Mantiene el orden relativo** de elementos con igual clave.

```
Entrada: [(Juan, 20), (Ana, 18), (Pedro, 20), (Luis, 18)]
                ↓ Ordenar por edad

Salida Estable:
[(Ana, 18), (Luis, 18), (Juan, 20), (Pedro, 20)]
 └─ Ana antes de Luis    └─ Juan antes de Pedro
    (orden original)        (orden original)
```

### Ordenamiento Inestable
**NO garantiza** el orden relativo de elementos con igual clave.

```
Entrada: [(Juan, 20), (Ana, 18), (Pedro, 20), (Luis, 18)]
                ↓ Ordenar por edad

Salida Inestable (posible):
[(Ana, 18), (Luis, 18), (Pedro, 20), (Juan, 20)]
 └─ Orden relativo NO preservado
```

---

## 📊 Comparación Visual

| Aspecto | Estable | Inestable |
|---------|---------|-----------|
| **Mantiene orden relativo** | ✅ Sí | ❌ No |
| **Velocidad** | Más lento | Más rápido |
| **Memoria** | Más memoria | Menos memoria |
| **Uso común** | Datos sensibles al orden | Performance crítica |
| **Ejemplos** | Merge Sort, Bubble Sort | Quick Sort, Heap Sort |

---

## 💻 Ejemplos en Rust

### Ordenamiento INESTABLE (Tu código actual)

**Archivo:** `Ordenamiento Inestable/hola2.rs`

```rust
fn main() {
    let mut data = vec![
        ("Juan", 20),
        ("Ana", 18),
        ("Pedro", 20),
        ("Luis", 18),
    ];

    // sort_unstable_by() = INESTABLE
    data.sort_unstable_by(|a, b| a.1.cmp(&b.1));

    println!("{:?}", data);
}
```

#### Desglose del código:

```rust
let mut data = vec![...];
```
- Crea un vector mutable de tuplas `(nombre, edad)`

```rust
data.sort_unstable_by(|a, b| a.1.cmp(&b.1))
```
- `sort_unstable_by()`: Método **inestable** de Rust
- `|a, b|`: Closure que recibe dos elementos
- `a.1`: Segundo elemento de la tupla (la edad)
- `cmp()`: Compara valores

#### 🎯 Salida posible:
```
[("Ana", 18), ("Luis", 18), ("Pedro", 20), ("Juan", 20)]
```

**Problema:** El orden de "Ana" y "Luis" (ambos 18) puede cambiar. Lo mismo con "Juan" y "Pedro" (ambos 20).

---

### Ordenamiento ESTABLE (Equivalente)

```rust
fn main() {
    let mut data = vec![
        ("Juan", 20),
        ("Ana", 18),
        ("Pedro", 20),
        ("Luis", 18),
    ];

    // sort_by() = ESTABLE
    data.sort_by(|a, b| a.1.cmp(&b.1));

    println!("{:?}", data);
}
```

#### Diferencia clave:
```rust
data.sort_by(...)  // ✅ ESTABLE - mantiene orden original
// vs
data.sort_unstable_by(...)  // ❌ INESTABLE - NO garantiza orden
```

#### 🎯 Salida garantizada:
```
[("Ana", 18), ("Luis", 18), ("Juan", 20), ("Pedro", 20)]
```

**Ventaja:** El orden original SIEMPRE se preserva para valores iguales.

---

## 🔍 Ejemplo Real: Por qué importa

### Escenario: Ordenar estudiantes por calificación

```rust
struct Estudiante {
    nombre: String,
    calificacion: f32,
    fecha_inscripcion: String,  // Fecha en que se inscribió
}

let mut estudiantes = vec![
    Estudiante { nombre: "Ana".to_string(), calificacion: 8.5, fecha_inscripcion: "2024-01-01".to_string() },
    Estudiante { nombre: "Juan".to_string(), calificacion: 8.5, fecha_inscripcion: "2024-01-03".to_string() },
    Estudiante { nombre: "Pedro".to_string(), calificacion: 7.0, fecha_inscripcion: "2024-01-02".to_string() },
];
```

### Con STABLE (sort_by):
```rust
estudiantes.sort_by(|a, b| a.calificacion.partial_cmp(&b.calificacion).unwrap());
```

**Resultado:**
```
Pedro (7.0, 2024-01-02)
Ana   (8.5, 2024-01-01) ← Mantiene orden: Ana antes (se inscribió primero)
Juan  (8.5, 2024-01-03) ← Juan después (se inscribió después)
```

### Con UNSTABLE (sort_unstable_by):
```rust
estudiantes.sort_unstable_by(|a, b| a.calificacion.partial_cmp(&b.calificacion).unwrap());
```

**Resultado posible:**
```
Pedro (7.0, 2024-01-02)
Juan  (8.5, 2024-01-03) ← Podría estar aquí (orden NO garantizado)
Ana   (8.5, 2024-01-01) ← O aquí
```

**Impacto:** Si necesitabas saber quién se inscribió primero entre los con mismo puntaje, ¡con inestable no es confiable!

---

## 📈 Métodos en Rust

### Ordenamientos Disponibles en Rust

#### Estables
| Método | Descripción | Complejidad |
|--------|-------------|-------------|
| `.sort()` | Ordena por defecto (estable) | O(n log n) |
| `.sort_by()` | Usa closure personalizado (estable) | O(n log n) |
| `.sort_by_key()` | Ordena por clave extrada (estable) | O(n log n) |

#### Inestables
| Método | Descripción | Complejidad |
|--------|-------------|-------------|
| `.sort_unstable()` | Rápido, no mantiene orden | O(n log n) |
| `.sort_unstable_by()` | Con closure, no mantiene orden | O(n log n) |
| `.sort_unstable_by_key()` | Con clave, no mantiene orden | O(n log n) |

---

## 🎯 Cuándo usar cada uno

### Usa ESTABLE cuando:
- ✅ Los datos ya tienen un orden importante
- ✅ Necesitas múltiples criterios de ordenamiento (ordenar, luego re-ordenar)
- ✅ Datos de registros donde el orden importa (logs, historiales)
- ✅ APIs o interfaces donde la estabilidad es garantía

**Ejemplo:**
```rust
// Ordenar por edad, luego por apellido
// La estabilidad asegura que quien está primero por apellido no cambié
datos.sort_by(|a, b| a.edad.cmp(&b.edad));
datos.sort_by(|a, b| a.apellido.cmp(&b.apellido));
```

### Usa INESTABLE cuando:
- ⚡ Performance es crítica
- ⚡ El orden relativo NO importa
- ⚡ Tienes millones de elementos
- ⚡ Necesitas menos memoria

**Ejemplo:**
```rust
// Procesar números sin importar orden de iguales
let mut numeros: Vec<i32> = (0..1_000_000).collect();
numeros.sort_unstable();  // Más rápido que sort()
```

---

## 🧪 Código Completo: Comparación

### Versión Estable
```rust
fn main() {
    let mut data = vec![
        ("Juan", 20),
        ("Ana", 18),
        ("Pedro", 20),
        ("Luis", 18),
    ];

    println!("Antes: {:?}", data);
    
    // ESTABLE - mantiene orden original para iguales
    data.sort_by(|a, b| a.1.cmp(&b.1));
    
    println!("Después (ESTABLE): {:?}", data);
}
```

**Salida:**
```
Antes: [("Juan", 20), ("Ana", 18), ("Pedro", 20), ("Luis", 18)]
Después (ESTABLE): [("Ana", 18), ("Luis", 18), ("Juan", 20), ("Pedro", 20)]
                    └─ Ana antes Luis (orden original)
                                    └─ Juan antes Pedro (orden original)
```

### Versión Inestable (Tu código)
```rust
fn main() {
    let mut data = vec![
        ("Juan", 20),
        ("Ana", 18),
        ("Pedro", 20),
        ("Luis", 18),
    ];

    println!("Antes: {:?}", data);
    
    // INESTABLE - NO garantiza orden de iguales
    data.sort_unstable_by(|a, b| a.1.cmp(&b.1));
    
    println!("Después (INESTABLE): {:?}", data);
}
```

**Salida posible:**
```
Antes: [("Juan", 20), ("Ana", 18), ("Pedro", 20), ("Luis", 18)]
Después (INESTABLE): [("Ana", 18), ("Luis", 18), ("Juan", 20), ("Pedro", 20)]
                      O también:
                     [("Luis", 18), ("Ana", 18), ("Pedro", 20), ("Juan", 20)]
                      O cualquier combinación de iguales
```

---

## 🔬 Internamente: Por qué Inestable es más rápido

### Ordenamiento Estable (Merge Sort)
```
1. Divide el array en mitades
2. Ordena recursivamente cada mitad
3. Combina mantiendo elementos iguales en orden
   ↳ Requiere espacio extra O(n) para la combinación
```

### Ordenamiento Inestable (Quick Sort)
```
1. Elige un pivote
2. Particiona: menores a la izquierda, mayores a la derecha
3. Ordena recursivamente cada partición
   ↳ NO necesita espacio extra, usa el mismo array
   ↳ Intercambios pueden desordenar iguales
```

---

## 📋 Tabla Resumen

```
┌──────────────────────────────────────────────────────────┐
│             ESTABLE vs INESTABLE                         │
├──────────────────────────────────────────────────────────┤
│ ESTABLE                 │ INESTABLE                       │
├─────────────────────────┼─────────────────────────────────┤
│ ✅ Orden relativo      │ ❌ Orden relativo no garantizado│
│ ✅ Predecible          │ ❌ Menos predecible             │
│ ✅ Seguro para datos   │ ✅ Más rápido                   │
│ ⚠️ Más lento           │ ⚠️ Menos memoria útil           │
│ ⚠️ Más memoria         │ ⚠️ Riesgoso si orden importa   │
│ sort()                 │ sort_unstable()                 │
│ sort_by()              │ sort_unstable_by()              │
│ sort_by_key()          │ sort_unstable_by_key()          │
└─────────────────────────┴─────────────────────────────────┘
```

---

## 🎓 Conclusión

### En Rust:
- **Usa `.sort()` por defecto** → Estable, seguro
- **Cambiar a `.sort_unstable()` solo si:**
  - Profiler demuestra que es cuello de botella
  - Orden relativo NO importa para tu caso
  - Trabajas con millones de elementos

### Tu código usa `sort_unstable_by()`:
```rust
data.sort_unstable_by(|a, b| a.1.cmp(&b.1));
```

✅ **Bien para:** orden por edad sin importar nombres  
⚠️ **Problema si:** necesitabas preservar orden de iguales

---

## 🚀 Prueba la diferencia

```bash
# Copia tu código de Ordenamiento Inestable
cd "xd"
cat ../ordenamientos\ agoritmos/Ordenamiento\ Inestable/hola2.rs

# Cámbialo a estable:
# sort_unstable_by → sort_by

# Ejecuta varias veces
cargo run
cargo run
cargo run

# Con sort_by: salida SIEMPRE igual
# Con sort_unstable_by: salida PUEDE variar (con structs complejos)
```

---

## 📚 Referencias

- [Rust Docs: Vec::sort vs Vec::sort_unstable](https://doc.rust-lang.org/std/vec/struct.Vec.html)
- Complejidad de tiempo: O(n log n) para ambos
- La estabilidad es garantía de Rust, no un defecto

