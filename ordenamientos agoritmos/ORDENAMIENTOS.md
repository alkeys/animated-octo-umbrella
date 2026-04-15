# Ordenamientos Estables vs Inestables

## 📌 Introducción

**¿Qué es un ordenamiento?**
- Organiza elementos según un criterio (mayor, menor, alfabético, etc.)

**La gran pregunta:** ¿Qué pasa cuando dos elementos tienen el **mismo valor**?
- En ordenamiento **ESTABLE**: Se mantiene el orden original
- En ordenamiento **INESTABLE**: El orden puede cambiar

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
// Ordena el vector `data` **en el lugar (in-place)** usando un algoritmo rápido pero **inestable**.
// - `sort_unstable_by` significa que NO garantiza mantener el orden original de elementos iguales.
// - Recibe una función de comparación (closure) que decide cómo ordenar.
//
// |a, b| -> son dos elementos del vector que se comparan.
// a.1 y b.1 -> acceden al segundo campo de cada elemento (por ejemplo, si es una tupla (x, y)).
// .cmp(&b.1) -> compara esos valores y devuelve:
//      - Less    => `a` va antes que `b`
//      - Greater => `a` va después que `b`
//      - Equal   => no importa el orden (y aquí puede cambiar por ser inestable)
//
// En resumen: ordena `data` de menor a mayor según el segundo valor de cada elemento,
// pero si hay elementos con el mismo valor, su orden relativo puede cambiar.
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
data.sort_by(...)  // ESTABLE - mantiene orden original
// vs
data.sort_unstable_by(...)  //  INESTABLE - NO garantiza orden
```


