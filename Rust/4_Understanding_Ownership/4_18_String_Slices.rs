/*
String Slices

• String slice String ke elements ke ek contiguous hisse ka reference hota hai.
• Banane ka tareeka: &s[starting_index..ending_index].
• starting_index slice ki pehli position hai, ending_index aakhiri position se ek zyada (ending shaamil nahi hota).
• Slice andar se start position (pointer) aur length store karta hai. Length = ending_index - starting_index.
• &s[6..11] ka matlab: s ke index 6 par pointer, length 5.
• 0 se shuru karna ho toh .. se pehli value hata do: &s[0..2] aur &s[..2] barabar hain.
• Aakhiri byte tak jana ho toh baad wali value hata do: &s[3..len] aur &s[3..] barabar hain.
• Poori string ka slice: &s[0..len] aur &s[..] barabar hain.
• String slice ka type &str hai.

first_word ko slice ke saath likhna:
• Return type &str. Space mile toh &s[0..i], warna poori string &s[..].
• Ab ek hi value milti hai jo underlying data se judi hui hai (start pointer + length).
• second_word bhi aise hi kaam karega: fn second_word(s: &String) -> &str.

Slices bug ko impossible bana dete hain:
• Pehle index wale version mein s.clear() ke baad index galat ho jata tha, par koi error nahi aata tha.
• Slice wale version mein compile-time error aata hai.
• Reason: word immutable reference hai, aur clear() ko mutable reference chahiye. Dono ek saath nahi ho sakte (borrowing rules).
• Compile time par errors ki poori class khatam ho jati hai.

String literals slices hain:
• let s = "Hello, world!"; ka type &str hai.
• Ye binary ke ek khaas point ko point karne wala slice hai.
• Isliye string literal immutable hota hai (&str immutable reference hai).
*/

/*
Is lesson mein hum ye cover karenge:

1. Slice syntax (&s[0..5])
2. Range shortcuts (.. ke saath start ya end hatana)
3. first_word jo &str return karta hai
4. Slice bug ko rokta hai (compile nahi hota)
5. String literal ek slice hai
*/

fn main() {
    slice_syntax(); // 1
    range_shortcuts(); // 2
    first_word_example(); // 3
    // 4: compile nahi hota, isliye neeche comment mein hai
    string_literal_example(); // 5
}

//----------------------------------------------------------------------------------------------------
// 1. Slice syntax
//----------------------------------------------------------------------------------------------------
// [start..end]: start shaamil, end shaamil NAHI.
fn slice_syntax() {
    let s = String::from("hello world");

    let hello = &s[0..5]; // index 0 se 4
    let world = &s[6..11]; // index 6 se 10 (index 5 par space hai)

    println!("{hello} {world}");

    //   s (String)                          heap
    //   ptr ──────────────────────────►  [ h e l l o _ w o r l d ]
    //   len = 11                           0 1 2 3 4 5 6 7 8 9 10
    //   cap = 11
    //
    //   world (&str)
    //   ptr ─────────────────────────────────────►  (index 6 se)
    //   len = 5
}

//----------------------------------------------------------------------------------------------------
// 2. Range shortcuts
//----------------------------------------------------------------------------------------------------
// Har line mein dono taraf ke slices barabar hain.
fn range_shortcuts() {
    let s = String::from("hello world");
    let len = s.len();

    println!("{} {}", &s[0..2], &s[..2]); // start 0 hai toh hata sakte ho
    println!("{} {}", &s[3..len], &s[3..]); // end len hai toh hata sakte ho
    println!("{} {}", &s[0..len], &s[..]); // dono hata do toh poori string
}

//----------------------------------------------------------------------------------------------------
// 3. first_word jo &str return karta hai
//----------------------------------------------------------------------------------------------------
// Pehle usize return hota tha, ab seedha string ka hissa (&str) return hota hai.
fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i]; // pehle space tak ka hissa
        }
    }

    &s[..] // space nahi mila, poori string
}

fn first_word_example() {
    let s = String::from("hello world");

    let word = first_word(&s);

    println!("the first word is: {word}");
}

//----------------------------------------------------------------------------------------------------
// 4. Slice bug ko rokta hai (compile nahi hota)
//----------------------------------------------------------------------------------------------------
// fn example4() {
//     let mut s = String::from("hello world");
//
//     let word = first_word(&s); // immutable borrow shuru
//
//     s.clear(); // error! clear() ko mutable reference chahiye
//
//     println!("the first word is: {word}"); // immutable borrow yahan tak zinda hai
// }
//
// error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable

//----------------------------------------------------------------------------------------------------
// 5. String literal ek slice hai
//----------------------------------------------------------------------------------------------------
fn string_literal_example() {
    // Type &str hai: binary ke us hisse ko point karne wala immutable slice.
    let s = "Hello, world!";

    println!("{s}");
}

/*  Terminal output:

hello world
he he
lo world lo world
hello world hello world
the first word is: hello
Hello, world!

*/