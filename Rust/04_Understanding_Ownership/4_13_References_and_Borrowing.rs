/*
References and Borrowing

• Problem: Listing 4-5 mein String wapas return karni padti thi, kyunki wo calculate_length mein move ho jati thi.
• Solution: value ki ownership dene ke bajay uska reference do.
• Reference ek pointer jaisa hai (address jise follow karke data tak pahunchte hain), par data ka owner koi aur variable rehta hai.
• Pointer se farq: reference guarantee deta hai ki wo apni poori life mein ek valid value ko hi point karega.
• & reference banata hai (&s1), aur parameter ka type bhi &String likhte hain.
• Reference banane ko borrowing kehte hain. Real life jaisa: kisi se cheez udhaar li, kaam khatam hone par wapas, tum owner nahi ho.
• Reference scope se bahar jaye toh value drop nahi hoti, kyunki reference ke paas ownership nahi hai.
• Isliye ownership wapas dene ke liye value return karne ki zaroorat nahi padti.
• Borrowed value ko modify nahi kar sakte (default mein reference immutable hota hai).
*/

/*
Is lesson mein hum ye cover karenge:

1. Reference se borrow karna (&String)
2. Borrowed value ko modify karne ki koshish (compile nahi hota)
*/

fn main() {

    //----------------------------------------------------------------------------------------------------
    // 1. References and Borrowing
    //----------------------------------------------------------------------------------------------------
    let s1 = String::from("hello");

    // &s1 se s1 ka reference gaya, ownership nahi gayi. s1 yahan abhi bhi valid hai.
    let len = calculate_length(&s1);

    println!("The length fo '{s1}' is {len}. ");

    //----------------------------------------------------------------------------------------------------
    // 2. Borrowed value ko modify karna (compile nahi hota)
    //----------------------------------------------------------------------------------------------------
    // Uncomment karoge toh compile error aayega, kyunki change() ka parameter immutable reference hai.
    //
    // let s = String::from("hello");
    // change(&s);
}

// s ek String ka reference hai: s1 ko sirf dekhta hai, uska owner nahi hai.
//
//      s                 s1                    heap
//   [ ptr ] ───────► [ ptr ] ───────► [ h e l l o ]
//                    [ len = 5 ]
//                    [ cap = 5 ]
fn calculate_length(s: &String) -> usize {
    s.len()
} // s scope se bahar gaya, par ownership nahi thi, isliye String drop nahi hoti.

// fn change(some_string: &String) {
//     some_string.push_str(", world");
// }
// error[E0596]: cannot borrow `*some_string` as mutable, as it is behind a `&` reference
// (Reference se value badalne ke liye &mut chahiye, wo agla topic hai.)

/*  Terminal output:

The length fo 'hello' is 5. 

*/