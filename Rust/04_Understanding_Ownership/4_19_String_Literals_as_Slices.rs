/*
Extra notes (References aur String Slices):

• & ka ulta dereferencing hai, jo dereference operator * se hota hai (Chapter 8 aur 15 mein aayega).
• String slice ke range indices valid UTF-8 character boundary par aane chahiye.
• Multibyte character ke beech mein slice banaoge toh program panic karke band ho jayega.
*/

fn main() {
    // "é" 2 bytes ka hota hai, isliye "héllo" mein: h = index 0, é = index 1 aur 2, l = index 3.
    let s = String::from("héllo");

    // Boundary par kata, isliye theek hai.
    let ok = &s[0..3]; // "hé"
    println!("{ok}");

    // Ye panic karega, kyunki index 2 'é' ke beech mein hai:
    // let bad = &s[0..2];
    // panic: byte index 2 is not a char boundary; it is inside 'é' (bytes 1..3) of `héllo`
}

/*  Terminal output:

hé

*/