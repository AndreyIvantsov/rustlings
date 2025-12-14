# Traits

A trait is a collection of methods.

Data types can implement traits. To do so, the methods making up the trait are defined for the data type. For example, the `String` data type implements the `From<&str>` trait. This allows a user to write `String::from("hello")`.

In this way, traits are somewhat similar to Java interfaces and C++ abstract classes.

Some additional common Rust traits include:

- `Clone` (the `clone` method)
- `Display` (which allows formatted display via `{}`)
- `Debug` (which allows formatted display via `{:?}`)

Because traits indicate shared behavior between data types, they are useful when writing generics.

/////////////////////////////////////////////////////////////////////////////////////////////////

Трейт — это набор методов.

Типы данных могут реализовывать трейты. Для этого для типа данных определяются методы, составляющие трейт. Например, тип данных `String` реализует трейт `From<&str>`. Это позволяет пользователю написать `String::from("hello")`.

Таким образом, трейты в некоторой степени похожи на интерфейсы Java и абстрактные классы C++.
                                                    ----------        ------------------

Некоторые дополнительные распространенные трейты Rust включают:

- `Clone` (метод `clone`)
- `Display` (который позволяет отображать форматированные данные с помощью `{}`)
- `Debug` (который позволяет отображать форматированные данные с помощью `{:?}`)

Поскольку трейты указывают на общее поведение между типами данных, они полезны при написании обобщений.

## Further information

- [Traits En](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [Traits Ru](https://doc.rust-lang.ru/book/ch10-02-traits.html)
