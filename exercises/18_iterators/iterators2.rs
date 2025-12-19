// In this exercise, you'll learn some of the unique advantages that iterators
// can offer.

// В этом упражнении вы узнаете о некоторых уникальных преимуществах итераторов,
// которые они могут предложить.

// TODO: Complete the `capitalize_first` function.
// "hello" -> "Hello"

// TODO: Завершить функцию `capitalize_first`.
// "hello" -> "Hello"
fn capitalize_first(input: &str) -> String {
    let mut chars = input.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            format!(
                "{}{}",
                first.to_uppercase().to_string(),
                input[1..].to_string()
            )
        }
    }
}

// TODO: Apply the `capitalize_first` function to a slice of string slices.
// Return a vector of strings.
// ["hello", "world"] -> ["Hello", "World"]

// TODO: Применить функцию `capitalize_first` к срезу строковых срезов.
// Возвращает вектор строк.
// ["hello", "world"] -> ["Hello", "World"]
fn capitalize_words_vector(words: &[&str]) -> Vec<String> {
    let mut res: Vec<String> = Vec::new();
    let words_inter = words.iter();

    for word in words_inter {
        res.push(String::from(capitalize_first(*word)));
    }
    res
}

// TODO: Apply the `capitalize_first` function again to a slice of string
// slices. Return a single string.
// ["hello", " ", "world"] -> "Hello World"

// TODO: Применить функцию `capitalize_first` еще раз к фрагменту строки
// фрагментов. Вернуть одну строку.
// ["hello", " ", "world"] -> "Hello World"
fn capitalize_words_string(words: &[&str]) -> String {
    let mut res = String::new();
    let words_inter = words.iter();

    for word in words_inter {
        let capitalize_word = capitalize_first(word);
        res.push_str(&capitalize_word);
    }
    res
}

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_success() {
        assert_eq!(capitalize_first("hello"), "Hello");
    }

    #[test]
    fn test_empty() {
        assert_eq!(capitalize_first(""), "");
    }

    #[test]
    fn test_iterate_string_vec() {
        let words = vec!["hello", "world"];
        assert_eq!(capitalize_words_vector(&words), ["Hello", "World"]);
    }

    #[test]
    fn test_iterate_into_string() {
        let words = vec!["hello", " ", "world"];
        assert_eq!(capitalize_words_string(&words), "Hello World");
    }
}
