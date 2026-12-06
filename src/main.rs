// fn main() {
//     // let name = "Alice";
//     // let age = 30;
//     // println!("Hello, {}! You are {} years old.", name, age);

//     // age();
//     // loop_var();
//     calculator();
// }

// fn age() {
//     let age: i32 = 30;
//     if age >= 18 {
//         println!("You are an adult.");
//     } else {
//         println!("You are a minor.");
//     }
// }

// fn loop_var() {
//     // for i in 1..6 {
//     //     println!("The number is: {}", i);
//     // }
//     // let mut count = 1;
//     // while count <= 10 {
//     //     println!("Count is: {}", count);
//     //     count += 1;
//     // }

//     let mut count = 0;

//     loop {
//         count += 1;

//         if count > 5 {

//              println!("Finished! {}", count);
//             break;
//         }
//     }

   
// }

// fn calculator() {
//     let num1 = 10;
//     let num2 = 5;

//     // let sum = num1 + num2;
//     // let difference = num1 - num2;
//     // let product = num1 * num2;
//     // let quotient = num1 / num2;

//     // println!("Sum: {}", sum);
//     // println!("Difference: {}", difference);
//     // println!("Product: {}", product);
//     // println!("Quotient: {}", quotient);

//     let result = match operator.trim() {
//     "+" => add(num1, num2),
//     "-" => subtract(num1, num2),
//     "*" => multiply(num1, num2),
//     "/" => {
//         if num2 == 0.0 {
//             println!("Error: Cannot divide by zero!");
//             return;
//         } else {
//             divide(num1, num2)
//         }
//     }
//     _ => {
//         println!("Invalid operator!");
//         return;
//     }
// };
// }

// fn add(a: f64, b: f64) -> f64 {
//     a + b
// }

// fn subtract(a: f64, b: f64) -> f64 {
//     a - b
// }

// fn multiply(a: f64, b: f64) -> f64 {
//     a * b
// }

// fn divide(a: f64, b: f64) -> f64 {
//     a / b
// }


// use std::io;

// fn add(a: f64, b: f64) -> f64 {
//     a + b
// }

// fn subtract(a: f64, b: f64) -> f64 { 
//     a - b
// }

// fn multiply(a: f64, b: f64) -> f64 {
//     a * b
// }

// fn divide(a: f64, b: f64) -> f64 {
//     a / b
// }

// fn main() {
//     let mut input = String::new();

//     // Accept first number
//     println!("Enter the first number:");
//     io::stdin().read_line(&mut input).unwrap();
//     let num1: f64 = input.trim().parse().unwrap();

//     // Clear input
//     input.clear();

//     // Accept second number
//     println!("Enter the second number:");
//     io::stdin().read_line(&mut input).unwrap();
//     let num2: f64 = input.trim().parse().unwrap();

//     // Clear input
//     input.clear();

//     // Accept operation
//     println!("Choose an operation (+, -, *, /):");
//     io::stdin().read_line(&mut input).unwrap();

//     // Use match to select operation
//     let result = match input.trim() {
//         "+" => add(num1, num2),
//         "-" => subtract(num1, num2),
//         "*" => multiply(num1, num2),
//         "/" => {
//             if num2 == 0.0 {
//                 println!("Error: Cannot divide by zero!");
//                 return;
//             } else {
//                 divide(num1, num2)
//             }
//         }
//         _ => {
//             println!("Invalid operator!");
//             return;
//         }
//     };

//     // Display result
//     println!("Result: {}", result);
// }


//ownership
// fn main() {
//     let name = String::from("Lateef");

//     let another_name = name;

//     println!("{}", another_name);
// }


//ownership clone
// fn main() {
//     let name = String::from("Lateef");

//     let another_name = name.clone();

//     println!("{}", name);
//     println!("{}", another_name);
// }

//borrowing
fn greet(name: &String) {
    println!("Hello, {}", name);
}

fn main() {
    let name = String::from("Lateef");

    greet(&name);

    println!("{}", name);
}