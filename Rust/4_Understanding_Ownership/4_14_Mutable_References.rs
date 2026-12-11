/*
Mutable References

• Borrowed value badalni ho toh mutable reference chahiye: &mut s banao, aur parameter ka type &mut String likho.
• Pehle variable ko mut banana zaroori hai (let mut s).
• Normal reference (&) immutable hota hai, usse value badal nahi sakte.

Restrictions:
• Ek value ka ek time par sirf EK mutable reference ho sakta hai (do &mut compile nahi hote).
• Mutable aur immutable reference ek saath nahi ho sakte.
• Multiple immutable references (&) allowed hain, kyunki sab sirf padh rahe hain.

Data race tab hoti hai jab ye teeno ek saath hon:
• Do ya zyada pointers ek hi data ko ek saath access karte hain.
• Kam se kam ek pointer data mein write kar raha hai.
• Access ko synchronize karne ka koi mechanism nahi hai.
Rust aisa code compile hi nahi hone deta, isliye data race runtime par aati hi nahi.

Reference ka scope:
• Reference ka scope wahan se shuru hota hai jahan wo banta hai, aur uske aakhiri use tak chalta hai.
• Isliye immutable references ka aakhiri use khatam hone ke baad mutable reference bana sakte ho.
*/

/*
Is lesson mein hum ye cover karenge:

1. Mutable reference (&mut)
2. Do mutable references ek saath (compile nahi hota)
3. Naye scope mein alag-alag mutable references
4. Mutable aur immutable reference mix karna (compile nahi hota)
5. Reference ka scope aakhiri use par khatam hota hai
*/

fn main() {
    example1_mutable_reference();
    // example2 aur example4 compile nahi hote, isliye unka code neeche comment mein hai.
    example3_new_scope();
    example5_reference_scope();
}

//----------------------------------------------------------------------------------------------------
// 1. Mutable reference (&mut)
//----------------------------------------------------------------------------------------------------
fn example1_mutable_reference() {
    let mut s = String::from("hello"); // 1. s ko mut banaya
    println!("{s}");

    change(&mut s); // 2. &mut s: mutable reference bana kar function ko diya
    println!("{s}"); // hello, world
}

// 3. Parameter ka type &mut String: function is value ko badal sakta hai (par owner nahi hai).
fn change(some_string: &mut String) {
    some_string.push_str(", world");
}

// Normal (&) reference se badalne ki koshish compile nahi hoti:
// fn change(some_string: &String) { some_string.push_str(", world"); }
// error[E0596]: cannot borrow `*some_string` as mutable, as it is behind a `&` reference

//----------------------------------------------------------------------------------------------------
// 2. Do mutable references ek saath (compile nahi hota)
//----------------------------------------------------------------------------------------------------
// fn example2() {
//     let mut s = String::from("hello");
//
//     let r1 = &mut s;
//     let r2 = &mut s; // r1 abhi zinda hai (neeche println mein use hoga)
//
//     println!("{r1}, {r2}");
// }
// error[E0499]: cannot borrow `s` as mutable more than once at a time

//----------------------------------------------------------------------------------------------------
// 3. Naye scope mein alag-alag mutable references
//----------------------------------------------------------------------------------------------------
// { } se naya scope banao. Pehla reference scope khatam hote hi chala jata hai,
// phir naya &mut bana sakte ho (bas ek saath nahi).
fn example3_new_scope() {
    let mut s = String::from("hello");

    {
        let r1 = &mut s;
        println!("{r1}");
    } // r1 yahan khatam

    let r2 = &mut s; // koi dikkat nahi
    println!("{r2}");
}

//----------------------------------------------------------------------------------------------------
// 4. Mutable aur immutable reference mix karna (compile nahi hota)
//----------------------------------------------------------------------------------------------------
// fn example4() {
//     let mut s = String::from("hello");
//
//     let r1 = &s; // theek
//     let r2 = &s; // theek
//     let r3 = &mut s; // BADI PROBLEM: r1 aur r2 abhi zinda hain
//
//     println!("{r1}, {r2}, and {r3}");
// }
// error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
//
// Reason: immutable reference wale expect karte hain ki unke neeche se value achanak nahi badlegi.

//----------------------------------------------------------------------------------------------------
// 5. Reference ka scope aakhiri use par khatam hota hai
//----------------------------------------------------------------------------------------------------
fn example5_reference_scope() {
    let mut s = String::from("hello");

    let r1 = &s; // theek
    let r2 = &s; // theek
    println!("{r1} and {r2}");
    // r1 aur r2 ka aakhiri use upar ho chuka, isliye unka scope yahin khatam.

    let r3 = &mut s; // ab theek hai, kyunki scopes overlap nahi karte
    println!("{r3}");
}

/*  Terminal output:

hello
hello, world
hello
hello
hello and hello
hello

*/