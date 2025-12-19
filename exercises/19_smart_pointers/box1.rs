// At compile time, Rust needs to know how much space a type takes up. This
// becomes problematic for recursive types, where a value can have as part of
// itself another value of the same type. To get around the issue, we can use a
// `Box` - a smart pointer used to store data on the heap, which also allows us
// to wrap a recursive type.
//
// The recursive type we're implementing in this exercise is the "cons list", a
// data structure frequently found in functional programming languages. Each
// item in a cons list contains two elements: The value of the current item and
// the next item. The last item is a value called `Nil`.

// Во время компиляции Rust необходимо знать, сколько места занимает тип. Это
// становится проблематичным для рекурсивных типов, где значение может содержать в себе
// другое значение того же типа. Чтобы обойти эту проблему, мы можем использовать
// `Box` — умный указатель, используемый для хранения данных в куче, который также позволяет нам
// оборачивать рекурсивный тип.
//
// Рекурсивный тип, который мы реализуем в этом упражнении, — это «список cons»,
// структура данных, часто встречающаяся в функциональных языках программирования. Каждый
// элемент списка cons содержит два элемента: значение текущего элемента и
// следующий элемент. Последний элемент — это значение, называемое `Nil`.

// TODO: Use a `Box` in the enum definition to make the code compile.
// TODO: Используйте `Box` в определении перечисления, чтобы код скомпилировался.
#[derive(PartialEq, Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

// TODO: Create an empty cons list.
// TODO: Создать пустой список условий.
fn create_empty_list() -> List {
    List::Nil
}

// TODO: Create a non-empty cons list.
// TODO: Создать непустой список cons.
fn create_non_empty_list() -> List {
    List::Cons(1, Box::new(create_empty_list()))
}

fn main() {
    println!("This is an empty cons list: {:?}", create_empty_list());
    println!(
        "This is a non-empty cons list: {:?}",
        create_non_empty_list(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_empty_list() {
        assert_eq!(create_empty_list(), List::Nil);
    }

    #[test]
    fn test_create_non_empty_list() {
        assert_ne!(create_empty_list(), create_non_empty_list());
    }
}
