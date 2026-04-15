// 📌 EJEMPLOS PRÁCTICOS: ORDENAMIENTOS ESTABLE vs INESTABLE

// ============================================================================
// EJEMPLO 1: Comparación básica (Como tu código)
// ============================================================================

fn ejemplo_1_basico() {
    println!("═══ EJEMPLO 1: Comparación Básica ═══\n");
    
    // Datos iguales para ambos
    let datos_estable = vec![
        ("Juan", 20),
        ("Ana", 18),
        ("Pedro", 20),
        ("Luis", 18),
    ];
    
    let mut datos_inestable = datos_estable.clone();
    
    println!("Datos originales:");
    println!("{:?}\n", datos_estable);
    
    // ESTABLE
    let mut copia_estable = datos_estable.clone();
    copia_estable.sort_by(|a, b| a.1.cmp(&b.1));
    println!("✅ Con sort_by() [ESTABLE]:");
    println!("{:?}", copia_estable);
    println!("   Ana antes de Luis: ✓ (orden original preservado)");
    println!("   Juan antes de Pedro: ✓ (orden original preservado)\n");
    
    // INESTABLE
    datos_inestable.sort_unstable_by(|a, b| a.1.cmp(&b.1));
    println!("⚡ Con sort_unstable_by() [INESTABLE]:");
    println!("{:?}", datos_inestable);
    println!("   Orden de iguales NO garantizado\n");
}

// ============================================================================
// EJEMPLO 2: Casos de uso reales - Estudiantes con calificaciones
// ============================================================================

#[derive(Debug, Clone)]
struct Estudiante {
    nombre: String,
    calificacion: f32,
    inscripcion: String,  // Fecha importante
}

fn ejemplo_2_estudiantes() {
    println!("═══ EJEMPLO 2: Ordenar Estudiantes por Calificación ═══\n");
    
    let mut estudiantes = vec![
        Estudiante { nombre: "Ana".to_string(), calificacion: 8.5, inscripcion: "01/01".to_string() },
        Estudiante { nombre: "Juan".to_string(), calificacion: 8.5, inscripcion: "03/01".to_string() },
        Estudiante { nombre: "Pedro".to_string(), calificacion: 7.0, inscripcion: "02/01".to_string() },
        Estudiante { nombre: "Luis".to_string(), calificacion: 8.5, inscripcion: "05/01".to_string() },
    ];
    
    println!("Originalmente:\n{:#?}\n", estudiantes);
    
    // RESULTADO CON ESTABLE
    let mut estable = estudiantes.clone();
    estable.sort_by(|a, b| {
        b.calificacion.partial_cmp(&a.calificacion).unwrap()  // descendente
    });
    
    println!("✅ ORDENAMIENTO ESTABLE (sort_by):");
    println!("Los 8.5 mantienen orden: Ana(01/01) → Juan(03/01) → Luis(05/01)");
    for (i, est) in estable.iter().enumerate() {
        println!("  {}. {} - {} puntos (inscripción: {})", i+1, est.nombre, est.calificacion, est.inscripcion);
    }
    println!();
    
    // RESULTADO CON INESTABLE (simulado)
    let mut inestable = estudiantes.clone();
    inestable.sort_unstable_by(|a, b| {
        b.calificacion.partial_cmp(&a.calificacion).unwrap()
    });
    
    println!("⚡ ORDENAMIENTO INESTABLE (sort_unstable_by):");
    println!("Order de 8.5 PUEDE variar (NO garantizado):");
    for (i, est) in inestable.iter().enumerate() {
        println!("  {}. {} - {} puntos (inscripción: {})", i+1, est.nombre, est.calificacion, est.inscripcion);
    }
    println!();
}

// ============================================================================
// EJEMPLO 3: Ordenamiento de números - Performance
// ============================================================================

fn ejemplo_3_performance() {
    println!("═══ EJEMPLO 3: Performance con muchos datos ═══\n");
    
    // Generar 100,000 números
    let numeros: Vec<i32> = (0..100_000).rev().collect();
    
    // ESTABLE
    let mut estable = numeros.clone();
    let ahora = std::time::Instant::now();
    estable.sort();  // El sort() por defecto es estable
    let tiempo_estable = ahora.elapsed();
    
    // INESTABLE
    let mut inestable = numeros.clone();
    let ahora = std::time::Instant::now();
    inestable.sort_unstable();  // sin garantía de estabilidad
    let tiempo_inestable = ahora.elapsed();
    
    println!("Ordenar 100,000 números:");
    println!("✅ sort() [ESTABLE]:        {:?}", tiempo_estable);
    println!("⚡ sort_unstable() [INESTABLE]: {:?}", tiempo_inestable);
    println!("Diferencia: {:?}", tiempo_estable.saturating_sub(tiempo_inestable));
    println!("(La diferencia suele ser pequeña en Rust modern)\n");
}

// ============================================================================
// EJEMPLO 4: Ordenamientos múltiples (donde estable es IMPORTANTE)
// ============================================================================

#[derive(Debug, Clone)]
struct Producto {
    nombre: String,
    categoria: String,
    precio: f32,
}

fn ejemplo_4_multiples_criterios() {
    println!("═══ EJEMPLO 4: Ordenamientos Múltiples ═══\n");
    
    let productos = vec![
        Producto { nombre: "Laptop A".to_string(), categoria: "Electrónica".to_string(), precio: 1500.0 },
        Producto { nombre: "Laptop B".to_string(), categoria: "Electrónica".to_string(), precio: 1200.0 },
        Producto { nombre: "Mouse".to_string(), categoria: "Periféricos".to_string(), precio: 25.0 },
        Producto { nombre: "Teclado A".to_string(), categoria: "Periféricos".to_string(), precio: 80.0 },
        Producto { nombre: "Monitor".to_string(), categoria: "Electrónica".to_string(), precio: 300.0 },
    ];
    
    println!("Productos originales:\n{:#?}\n", productos);
    
    // CON ESTABLE: podemos hacer ordenamientos en cadena
    let mut resultado = productos.clone();
    
    // 1. Primero ordena por precio
    resultado.sort_by(|a, b| a.precio.partial_cmp(&b.precio).unwrap());
    println!("Paso 1 - Ordena por PRECIO (ESTABLE):");
    for p in &resultado { println!("  {}: ${}", p.nombre, p.precio); }
    println!();
    
    // 2. Luego ordena por categoría (ESTABLE mantiene el orden de precios)
    resultado.sort_by(|a, b| a.categoria.cmp(&b.categoria));
    println!("Paso 2 - Ordena por CATEGORÍA (ESTABLE mantiene orden de precios):");
    for p in &resultado { println!("  {}: {} - ${}", p.nombre, p.categoria, p.precio); }
    println!("\n✓ Resultado: Primero Electrónica (por precio), luego Periféricos (por precio)");
    println!("  Esto funciona porque sort() es ESTABLE\n");
    
    // CON INESTABLE: no es confiable para múltiples criterios
    let mut inestable = productos.clone();
    inestable.sort_unstable_by(|a, b| a.precio.partial_cmp(&b.precio).unwrap());
    inestable.sort_unstable_by(|a, b| a.categoria.cmp(&b.categoria));
    println!("⚠️ Con sort_unstable_by():");
    println!("La segunda clasificación PUEDE perder el orden de precio");
    println!("(aunque en este caso pequeño probablemente coincida)\n");
}

// ============================================================================
// EJEMPLO 5: Tu código actual (Ordenamiento Inestable)
// ============================================================================

fn ejemplo_5_tu_codigo() {
    println!("═══ EJEMPLO 5: Tu Código Actual ═══\n");
    
    let mut data = vec![
        ("Juan", 20),
        ("Ana", 18),
        ("Pedro", 20),
        ("Luis", 18),
    ];
    
    println!("Antes: {:?}", data);
    
    // Tu código usa esto:
    data.sort_unstable_by(|a, b| a.1.cmp(&b.1));
    
    println!("Después (tu código):\n{:?}\n", data);
    
    println!("Análisis:");
    println!("  - Ordena por edad (segundo elemento) ✓");
    println!("  - Es INESTABLE (no mantiene orden de nombres) ⚠️");
    println!("  - Para este caso particular, funciona bien");
    println!("  - Si necesitaras orden de nombres, usar sort_by() en lugar de sort_unstable_by()\n");
}

// ============================================================================
// MAIN
// ============================================================================

fn main() {
    println!("\n╔════════════════════════════════════════════════════════════════╗");
    println!("║   COMPARACIÓN: ORDENAMIENTOS ESTABLES vs INESTABLES EN RUST    ║");
    println!("╚════════════════════════════════════════════════════════════════╝\n");
    
    ejemplo_1_basico();
    println!("\n");
    
    ejemplo_2_estudiantes();
    println!("\n");
    
    ejemplo_3_performance();
    println!("\n");
    
    ejemplo_4_multiples_criterios();
    println!("\n");
    
    ejemplo_5_tu_codigo();
    
    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║                     FIN DE EJEMPLOS                            ║");
    println!("╚════════════════════════════════════════════════════════════════╝\n");
    
    println!("📌 RESUMEN:\n");
    println!("  ✅ sort()                → ESTABLE (mantiene orden de iguales)");
    println!("  ✅ sort_by()             → ESTABLE");
    println!("  ✅ sort_by_key()         → ESTABLE");
    println!("  ⚡ sort_unstable()       → INESTABLE (más rápido)");
    println!("  ⚡ sort_unstable_by()    → INESTABLE (más rápido)");
    println!("  ⚡ sort_unstable_by_key()→ INESTABLE (más rápido)\n");
    
    println!("📊 CUÁNDO USAR:\n");
    println!("  Usa ESTABLE cuando: orden relativo importa");
    println!("  Usa INESTABLE cuando: performance es crítica y orden NO importa\n");
}
