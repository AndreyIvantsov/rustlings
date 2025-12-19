// In this exercise, we are given a `Vec` of `u32` called `numbers` with values
// ranging from 0 to 99. We would like to use this set of numbers within 8
// different threads simultaneously. Each thread is going to get the sum of
// every eighth value with an offset.
//
// The first thread (offset 0), will sum 0, 8, 16, …
// The second thread (offset 1), will sum 1, 9, 17, …
// The third thread (offset 2), will sum 2, 10, 18, …
// …
// The eighth thread (offset 7), will sum 7, 15, 23, …
//
// Each thread should own a reference-counting pointer to the vector of
// numbers. But `Rc` isn't thread-safe. Therefore, we need to use `Arc`.
//
// Don't get distracted by how threads are spawned and joined. We will practice
// that later in the exercises about threads.

// В этом упражнении нам дан вектор `numbers` типа `u32` со значениями от 0 до 99.
// Мы хотим использовать этот набор чисел одновременно в 8
// разных потоках. Каждый поток будет получать сумму каждого восьмого значения со смещением.
//
// Первый поток (смещение 0) будет суммировать 0, 8, 16, …
// Второй поток (смещение 1) будет суммировать 1, 9, 17, …
// Третий поток (смещение 2) будет суммировать 2, 10, 18, …
// …
// Восьмой поток (смещение 7) будет суммировать 7, 15, 23, …
//
// Каждый поток должен иметь указатель с подсчетом ссылок на вектор чисел.
// Но `Rc` не является потокобезопасным. Поэтому нам нужно использовать `Arc`.
//
// Не отвлекайтесь на то, как создаются и объединяются потоки. Мы попрактикуемся в этом позже в упражнениях по потокам.

// Don't change the lines below.
// Не изменяйте строки ниже.
#![forbid(unused_imports)]
use std::{sync::Arc, thread};

fn main() {
    let numbers: Vec<_> = (0..100u32).collect();

    // TODO: Define `shared_numbers` by using `Arc`.
    // TODO: Определить `shared_numbers` с помощью `Arc`.
    // let shared_numbers = Arc::new(numbers.iter().map(|num| Mutex::new(num)));
    let shared_numbers = Arc::new(numbers);

    let mut join_handles = Vec::new();

    for offset in 0..8 {
        // TODO: Define `child_numbers` using `shared_numbers`.
        // TODO: Определить `child_numbers` с помощью `shared_numbers`.
        let child_numbers = Arc::clone(&shared_numbers);

        let handle = thread::spawn(move || {
            let sum: u32 = child_numbers.iter().filter(|&&n| n % 8 == offset).sum();
            println!("Sum of offset {offset} is {sum}");
        });

        join_handles.push(handle);
    }

    for handle in join_handles.into_iter() {
        handle.join().unwrap();
    }
}
