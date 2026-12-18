fn fizzbuzz(numero: &u32) -> String {
    let regole = [
        (3, "Fizz"),
        (5, "Buzz"),
        (7, "Bazz")
    ];

    let risultato: String = 
        regole.iter()
              .filter(|(divisore, _)| numero % divisore == 0)
              .map(|(_, testo)| *testo)
              .collect();

    if risultato.is_empty() { numero.to_string() } else { risultato }
}

fn main() {
    for numero in 1..=100 {
        println!("{}", fizzbuzz(&numero));
    }
}


#[cfg(test)]
mod tests {
    use super::fizzbuzz;
    use proptest::prelude::*;

    #[test]
    fn restituisce_il_numero_se_nessuna_regola_corrisponde() {
        assert_eq!(fizzbuzz(&1), "1")
    }

    proptest! {
        #[test]
        fn applica_le_regole(numero in any::<u32>()) {
            let divisibilita = (
                numero % 3 == 0,
                numero % 5 == 0,
                numero % 7 == 0,
            );

            let atteso = match divisibilita {
                (false, false, false) => numero.to_string(),
                (true,  false, false) => "Fizz".to_string(),
                (false, true,  false) => "Buzz".to_string(),
                (false, false, true)  => "Bazz".to_string(),
                (true,  true,  false) => "FizzBuzz".to_string(),
                (true,  false, true)  => "FizzBazz".to_string(),
                (false, true,  true)  => "BuzzBazz".to_string(),
                (true,  true,  true)  => "FizzBuzzBazz".to_string(),
            };

            prop_assert_eq!(fizzbuzz(&numero), atteso);
        }
    }
}