/*
4.12 Return Values and Scope

• Value return karne se bhi ownership transfer hoti hai.
• Value ko dusre variable mein assign karne par wo move hoti hai.
• Heap data wala variable scope se bahar jaye toh drop se clean up hota hai, jab tak uski ownership kisi aur ko move na ho gayi ho.
• Har function mein ownership lena aur phir wapas return karna tedious hai.
• Function ko value sirf use karne deni ho (ownership na dein), toh hamesha wapas return karna padta hai.
• Rust tuple se multiple values return karne deta hai (Listing 4-5).
• Is jhanjhat ka solution: references (ownership transfer kiye bina value use karna). Agla topic.
*/

/*
Is lesson mein hum ye cover karenge:

1. Return value se ownership ka transfer
2. Tuple se multiple values return karna
*/

fn main() {
    return_values_example(); // 1
    tuple_return_example(); // 2
}

//----------------------------------------------------------------------------------------------------
// 1. Return values aur ownership transfer
//----------------------------------------------------------------------------------------------------
fn return_values_example() {
    let s1 = gives_ownership(); // function ki return value s1 mein move hoti hai
    println!("{s1}");

    let s2 = String::from("hello"); // s2 scope mein aaya
    println!("{s2}");

    let s3 = takes_and_gives_back(s2); // s2 function mein move hui, aur function ne wapas s3 ko de di
    println!("{s3}");

    // s2 yahan use nahi kar sakte (move ho chuka hai).
} // Yahan s3 aur s1 drop hote hain. s2 move ho chuka tha, isliye uske liye kuch nahi hota.

// Ye function apni banayi value caller ko de deta hai (caller ko ownership milti hai).
fn gives_ownership() -> String {
    let some_string = String::from("yours");

    some_string // return hui aur caller mein move ho gayi (semicolon nahi hai)
}

// String leta hai aur wahi String wapas return kar deta hai.
fn takes_and_gives_back(a_string: String) -> String {
    a_string // return hui aur caller mein move ho gayi
}

//----------------------------------------------------------------------------------------------------
// 2. Tuple se multiple values return karna (Listing 4-5)
//----------------------------------------------------------------------------------------------------
// Function ko String doge toh ownership chali jati hai. Wapas chahiye toh return karni padti hai.
// Isliye tuple mein String aur length dono wapas bhejte hain.
fn tuple_return_example() {
    let s1 = String::from("hello");

    let (s2, len) = calculate_length(s1); // s1 move hui, s2 mein wapas aayi

    println!("The length of '{s2}' is {len}.");
}

fn calculate_length(s: String) -> (String, usize) {
    let length = s.len(); // len() String ki length bytes mein deta hai

    (s, length) // tuple: String wapas + length
}

/*  Terminal output:

yours
hello
hello
The length of 'hello' is 5.

*/