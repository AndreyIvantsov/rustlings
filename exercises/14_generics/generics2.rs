// This powerful wrapper provides the ability to store a positive integer value.
// Эта мощная оболочка позволяет хранить положительное целочисленное значение.

// TODO: Rewrite it using a generic so that it supports wrapping ANY type.
// TODO: Переписать код, используя обобщенный тип, чтобы он поддерживал обертывание ЛЮБОГО типа.
struct Wrapper<T> {
    value: T,
}

// TODO: Adapt the struct's implementation to be generic over the wrapped value.
// TODO: Адаптировать реализацию структуры, чтобы она была универсальной по отношению к обернутому значению.
impl<T> Wrapper<T> {
    fn new(value: T) -> Self {
        Wrapper { value }
    }
}

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_u32_in_wrapper() {
        assert_eq!(Wrapper::new(42).value, 42);
    }

    #[test]
    fn store_str_in_wrapper() {
        assert_eq!(Wrapper::new("Foo").value, "Foo");
    }
}
