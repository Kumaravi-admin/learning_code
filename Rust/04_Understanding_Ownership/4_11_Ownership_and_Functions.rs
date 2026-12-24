/*
4.11 Ownership and Functions

• Function ko value pass karna waisa hi hai jaisa variable ko value assign karna: move ya copy hota hai.
• String (heap wala type) function mein pass karne par move hoti hai.
• i32 (Copy trait wala type) function mein pass karne par copy hota hai.
• Variables kab scope mein aate hain aur kab bahar jaate hain, ye comments mein dikhaya gaya hai.
*/

/*
Is lesson mein hum ye cover karenge:

1. String function mein pass karna (move)
2. Integer function mein pass karna (copy)
*/

fn main() {

    // 1. String move hoti hai
    let s = String::from("hello"); // s scope mein aaya

    takes_ownership(s); // s ki value function mein move ho gayi.
                        // Ab s yahan valid nahi hai (use karoge toh compile error aayega).

    // 2. Integer copy hota hai
    let x = 5; // x scope mein aaya

    makes_copy(x); // i32 par Copy trait hai, isliye x ki copy gayi.
                   // x abhi bhi valid hai, baad mein use kar sakte ho.

} // Yahan x scope se bahar gaya. s move ho chuka tha, isliye uske liye kuch nahi hota.

// some_string ka owner ab ye function hai.
fn takes_ownership(some_string: String) {
    println!("{some_string}");
} // Function khatam: some_string scope se bahar, drop() chala, heap memory free.

// some_integer x ki copy hai, asli x nahi.
fn makes_copy(some_integer: i32) {
    println!("{some_integer}");
} // Function khatam: copy scope se bahar, koi special kaam nahi.

/*  Terminal output:

hello
5

*/