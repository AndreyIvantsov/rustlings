// `Vec<T>` is generic over the type `T`. In most cases, the compiler is able to
// infer `T`, for example after pushing a value with a concrete type to the vector.
// But in this exercise, the compiler needs some help through a type annotation.

// `Vec<T>` является обобщенным типом для `T`. В большинстве случаев компилятор способен
// вывести `T`, например, после добавления значения с конкретным типом в вектор.
// Но в этом упражнении компилятору потребуется помощь в виде аннотации типа.

fn main() {
    // TODO: Fix the compiler error by annotating the type of the vector
    // `Vec<T>`. Choose `T` as some integer type that can be created from
    // `u8` and `i8`.

    // TODO: Исправить ошибку компилятора, указав тип вектора `Vec<T>`.
    // Выберите `T` как некоторый целочисленный тип, который может быть создан из
    // `u8` и `i8`.
    let mut numbers: Vec<i64> = Vec::new();

    // Don't change the lines below.
    let n1: u8 = 42;
    numbers.push(n1.into());
    let n2: i8 = -1;
    numbers.push(n2.into());

    println!("{numbers:?}");
}
