# learning-rust-with-katas

Una raccolta di kata (esercizi guidati) per imparare Rust.

## Struttura

Ogni kata è in una cartella separata con il proprio progetto Cargo.

## Kata disponibili

### FizzBuzz (`fizzbuzz/`)

Il classico FizzBuzz con regole componibili: i numeri divisibili per 3, 5 e 7 vengono sostituiti rispettivamente da "Fizz", "Buzz" e "Bazz" (in combinazione).

**Caratteristiche**:
- Regole data-driven: aggiungere un divisore e la sua parola senza toccare la logica
- Test con property-based testing (`proptest`)

**Esecuzione**:
```bash
cd fizzbuzz
cargo run
cargo test
```

## Requisiti

- [Rust](https://www.rust-lang.org/tools/install) (edizione 2024)
