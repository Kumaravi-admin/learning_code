/*
Dangling References

• Dangling pointer: aisa pointer jo memory ki us location ko point karta hai jo free ho chuki hai (ya kisi aur ko de di gayi hai).
• Pointer wali languages mein ye galti se ban jana aasaan hai.
• Rust compiler guarantee deta hai ki reference kabhi dangling nahi hoga.
• Compiler dekhta hai ki data ka scope reference ke scope se pehle khatam na ho.
• Dangling reference banane ki koshish compile-time error deti hai (error: missing lifetime specifier).
• Error ki asli wajah: function ke return type mein borrowed value hai, par aisi koi value hi nahi jisse borrow ho sake.
• Lifetimes Chapter 10 mein aayenge.
*/


/*
Is lesson mein hum ye cover karenge:

1. Dangling reference (compile nahi hota)
2. Fix: String ko seedha return karna (ownership move)
*/

fn main() {
    let s = no_dangle(); // 2
    println!("{s}");
}

//----------------------------------------------------------------------------------------------------
// 1. Dangling reference (compile nahi hota)
//----------------------------------------------------------------------------------------------------
// fn dangle() -> &String {            // &String return karna chahta hai
//     let s = String::from("hello");  // s function ke andar banti hai
//
//     &s                              // s ka reference return kiya
// }                                   // Yahan s drop ho gayi, memory free. Reference ab kisi invalid memory ko point karega. KHATRA!
//
// error[E0106]: missing lifetime specifier
// help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from

//----------------------------------------------------------------------------------------------------
// 2. Fix: seedha String return karo
//----------------------------------------------------------------------------------------------------
// Reference nahi, poori String return hoti hai, isliye ownership caller ko move ho jati hai.
// s drop nahi hoti, kyunki ab uska owner caller hai.
fn no_dangle() -> String {
    let s = String::from("hello");

    s // semicolon nahi hai, isliye ye expression hai aur return hota hai
}

/*  Terminal output:

hello

*/