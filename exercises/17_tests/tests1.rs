// Tests are important to ensure that your code does what you think it do.

// Тесты важны для того, чтобы убедиться, что ваш код делает то, что,
// по вашему мнению, он должен делать.

fn is_even(n: i64) -> bool {
    n % 2 == 0
}

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    // TODO: Import `is_even`. You can use a wildcard to import everything in
    // the outer module.

    // TODO: Импортировать `is_even`. Вы можете использовать подстановочный
    // знак для импорта всего содержимого внешнего модуля.

    use crate::is_even;

    #[test]
    fn you_can_assert() {
        // TODO: Test the function `is_even` with some values.
        // TODO: Протестировать функцию `is_even` с некоторыми значениями.
        assert!(is_even(10));
        assert!(!is_even(11));
    }
}
