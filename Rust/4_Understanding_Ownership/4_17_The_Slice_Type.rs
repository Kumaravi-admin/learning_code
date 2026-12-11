/*
The Slice Type

• Slice kisi collection ke elements ke ek contiguous sequence ko reference karta hai.
• Slice ek tarah ka reference hai, isliye uske paas ownership nahi hoti.
• Problem: ek function jo spaces se alag words ki string leta hai aur pehla word return karta hai (space na mile toh poori string).
• Is section mein sirf ASCII maan rahe hain. UTF-8 ki baat Chapter 8 mein hai.
• Slices ke bina: first_word(s: &String) -> ?  Return type kya ho, kyunki string ke hisse ko batane ka koi tareeka nahi.
• Tareeka: word ke end ka index (usize) return karo.
• as_bytes() String ko bytes ke array mein badalta hai.
• iter().enumerate() har element ko tuple (index, element ka reference) mein deta hai. for (i, &item) se us tuple ko destructure karte hain.
• b' ' byte literal hai jo space ko represent karta hai.
• Space mile toh uska position return karo, warna s.len().

Problem is approach mein:
• Return hua usize sirf &String ke context mein meaningful hai, par wo String se alag value hai.
• s.clear() ke baad bhi word mein 5 bacha rehta hai, aur compiler koi error nahi deta. Index data se out of sync ho gaya (bug).
• second_word jaisa function (start, end) dono indices maange toh aur fragile ho jata hai: teen unrelated values ko sync mein rakhna padta hai.
• Solution: string slices (agla topic).
*/

/*
Is lesson mein hum ye cover karenge:

1. first_word: pehle word ke end ka index return karna
2. Problem: index String se out of sync ho sakta hai
*/

fn main() {
    let mut s = String::from("hello world");

    //----------------------------------------------------------------------------------------------------
    // 1. first_word: pehle word ke end ka index
    //----------------------------------------------------------------------------------------------------
    let word = first_word(&s); // "hello" ke baad space index 5 par hai, isliye word = 5
    println!("{word}"); // 5

    //----------------------------------------------------------------------------------------------------
    // 2. Problem: index String se out of sync ho sakta hai
    //----------------------------------------------------------------------------------------------------
    s.clear(); // String khaali ho gayi

    // word ab bhi 5 hai, jabki s mein koi word hi nahi bacha.
    // Compiler isko pakad nahi sakta, kyunki word ka s se koi connection nahi hai.
    // println!("{word}"); // compile hota hai aur 5 hi print karta hai (galat!)
}

// s sirf padhna hai, ownership nahi chahiye, isliye &String.
fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes(); // String ko bytes ke array mein badla

    // enumerate se (index, &byte) milta hai. &item se byte ki value direct milti hai.
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i; // pehla space mila, uska index return karo
        }
    }

    s.len() // space nahi mila, poori string ek hi word hai
}

/*  Terminal output:

5

*/