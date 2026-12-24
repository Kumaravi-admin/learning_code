/*
Defining and Instantiating Structs

• Struct tuple jaisa hai (multiple related values ek saath), par har field ka naam hota hai.
• Tuple mein order par depend karna padta hai, struct mein naam se access hota hai, isliye struct zyada flexible hai.
• Fields alag-alag types ke ho sakte hain.
• Define: struct keyword + naam. Naam us data ka matlab batane wala ho. Curly brackets mein fields ke naam aur types.
• Instance banana: struct ka naam + curly brackets mein key: value pairs. Fields ko declare karne wale order mein likhna zaroori nahi.
• Struct definition ek general template hai, instance us template ko asli data se bharta hai.
• Field ki value dot notation se milti hai: user1.email.
• Value badalni ho toh poora instance mut hona chahiye. Rust sirf kuch fields ko mut mark karne nahi deta.
• Function ka last expression naya struct instance ho sakta hai, wo implicitly return ho jata hai.
• Parameter ka naam field ke naam jaisa rakhna sensible hai, par har naam do baar likhna tedious hai. Iska shorthand agla topic hai.
*/

/*
Is lesson mein hum ye cover karenge:

1. Struct define karna
2. Struct ka instance banana
3. Dot notation se field access aur change karna (mut)
4. Function se struct return karna (build_user)
*/

//----------------------------------------------------------------------------------------------------
// 1. Struct define karna
//----------------------------------------------------------------------------------------------------
// Ye ek template hai: abhi koi data nahi, sirf fields ke naam aur types.
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn main() {

    //----------------------------------------------------------------------------------------------------
    // 2. Instance banana
    //----------------------------------------------------------------------------------------------------
    // Har field ke liye key: value. Order wahi hona zaroori nahi jo struct mein hai.
    let user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };

    // Dot notation se field ki value padho.
    println!("user1 email: {}", user1.email);

    //----------------------------------------------------------------------------------------------------
    // 3. Field badalna (poora instance mut hona chahiye)
    //----------------------------------------------------------------------------------------------------
    let mut user2 = User {
        active: true,
        username: String::from("anotherusername456"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };

    user2.email = String::from("anothereemail@example.com"); // dot notation se nayi value
    println!("user2 email: {}", user2.email);

    // Sirf ek field ko mut nahi bana sakte. mut lagana ho toh poore instance par (let mut user2).

    //----------------------------------------------------------------------------------------------------
    // 4. Function se struct return karna
    //----------------------------------------------------------------------------------------------------
    let user3 = build_user(String::from("user3@example.com"), String::from("user3name"));

    println!(
        "user3: active = {}, username = {}, email = {}, sign_in_count = {}",
        user3.active, user3.username, user3.email, user3.sign_in_count
    );
}

// Function ka last expression naya User hai (semicolon nahi), isliye wahi return hota hai.
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username: username, // parameter ka naam aur field ka naam same, isliye do baar likhna pada
        email: email,
        sign_in_count: 1,
    }
}

/*  Terminal output:

user1 email: someone@example.com
user2 email: anothereemail@example.com
user3: active = true, username = user3name, email = user3@example.com, sign_in_count = 1

*/
