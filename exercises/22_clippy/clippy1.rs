// The Clippy tool is a collection of lints to analyze your code so you can
// catch common mistakes and improve your Rust code.
//
// For these exercises, the code will fail to compile when there are Clippy
// warnings. Check Clippy's suggestions from the output to solve the exercise.

// Инструмент Clippy — это набор линтеров для анализа вашего кода, с помощью которых вы можете
// выявлять распространённые ошибки и улучшать свой код на Rust.
//
// В этих упражнениях код не будет компилироваться при наличии предупреждений Clippy.
// Чтобы решить упражнение, ознакомьтесь с предложениями Clippy в выводе.

fn main() {
    // TODO: Fix the Clippy lint in this line.
    let pi = std::f32::consts::PI;
    let radius: f32 = 5.0;

    let area = pi * radius.powi(2);

    println!("The area of a circle with radius {radius:.2} is {area:.5}");
}
