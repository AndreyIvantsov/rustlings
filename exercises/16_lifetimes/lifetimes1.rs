// The Rust compiler needs to know how to check whether supplied references are
// valid, so that it can let the programmer know if a reference is at risk of
// going out of scope before it is used. Remember, references are borrows and do
// not own their own data. What if their owner goes out of scope?

// Компилятору Rust необходимо знать, как проверять, являются ли предоставленные ссылки
// допустимыми, чтобы он мог сообщить программисту, если ссылка находится под угрозой выхода из области видимости,
// до того, как она будет использована. Помните, что ссылки — это заимствования, и они
// не владеют своими собственными данными. Что, если их владелец выйдет из области видимости?

// TODO: Fix the compiler error by updating the function signature.
// TODO: Исправить ошибку компилятора, обновив сигнатуру функции.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest() {
        assert_eq!(longest("abcd", "123"), "abcd");
        assert_eq!(longest("abc", "1234"), "1234");
    }
}
