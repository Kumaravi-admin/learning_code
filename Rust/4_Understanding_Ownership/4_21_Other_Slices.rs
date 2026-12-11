/*
Other Slices

• String slices sirf strings ke liye hain, par ek zyada general slice type bhi hai.
• Array ke hisse ko bhi slice se refer kar sakte hain: &a[1..3].
• Is slice ka type &[i32] hai.
• Ye string slice ki tarah hi kaam karta hai: pehle element ka reference aur length store karta hai.
• Aise slices doosre collections ke liye bhi use honge (vectors, Chapter 8).
*/

/*
Is lesson mein hum ye cover karenge:

1. Array ka slice (&[i32])
*/

fn main() {

    //----------------------------------------------------------------------------------------------------
    // 1. Array ka slice
    //----------------------------------------------------------------------------------------------------
    let a = [1, 2, 3, 4, 5];

    // [1..3]: index 1 se 2 (end shaamil nahi), bilkul string slice jaisa.
    // Type &[i32] hai: pehle element ka reference + length (2).
    let slice = &a[1..3];

    // Slice [2, 3] ke barabar hai, nahi toh program yahin panic karta.
    assert_eq!(slice, &[2, 3]);

    println!("{:?}", slice); // {:?} array ya slice ko print karne ke liye
}

/*  Terminal output:

[2, 3]

*/