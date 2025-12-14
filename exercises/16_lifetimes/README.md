# Lifetimes

### En
Lifetimes tell the compiler how to check whether references live long
enough to be valid in any given situation. For example lifetimes say
"make sure parameter 'a' lives as long as parameter 'b' so that the return
value is valid".

They are only necessary on borrows, i.e. references,
since copied parameters or moves are owned in their scope and cannot
be referenced outside. Lifetimes mean that calling code of e.g. functions
can be checked to make sure their arguments are valid. Lifetimes are
restrictive of their callers.

If you'd like to learn more about lifetime annotations, the
[lifetimekata](https://tfpk.github.io/lifetimekata/) project
has a similar style of exercises to Rustlings, but is all about
learning to write lifetime annotations.

### Ru
Время жизни указывает компилятору, как проверить, достаточно ли долго существуют ссылки, 
чтобы быть действительными в любой данной ситуации. Например, время жизни говорит:
"убедитесь, что параметр 'a' существует столько же, сколько параметр 'b', чтобы возвращаемое 
значение было действительным".

Они необходимы только для заимствований, т.е. ссылок,
поскольку скопированные параметры или перемещения принадлежат в их области видимости и не могут быть
ссылаться за её пределы. Время жизни означает, что вызывающий код, например, функций,
может быть проверен на действительность их аргументов. Время жизни ограничивает вызывающие коды.

Если вы хотите узнать больше об аннотациях времени жизни, проект [lifetimekata](https://tfpk.github.io/lifetimekata/)
предлагает упражнения, похожие на Rustlings, но посвященные
научению писать аннотации времени жизни.

## Further information

- [Lifetimes (in Rust By Example)](https://doc.rust-lang.org/stable/rust-by-example/scope/lifetime.html)
- [Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
