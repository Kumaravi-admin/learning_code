/*
Using the Field Init Shorthand

• Jab parameter ka naam aur struct field ka naam bilkul same ho, toh email: email likhne ki jagah sirf email likh sakte ho.
• Behavior bilkul same rehta hai, bas username aur email ki repetition khatam ho jati hai.
• Ye shorthand tab kaam karta hai jab field aur variable ka naam same ho.
*/

/*
Is lesson mein hum ye cover karenge:

1. Pehle ka tarika: email: email (repeat)
2. Field init shorthand: sirf email
*/

struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn main() {
    let user1 = build_user_long(String::from("a@example.com"), String::from("aname"));
    let user2 = build_user(String::from("b@example.com"), String::from("bname"));

    println!("user1: {} {}", user1.username, user1.email);
    println!("user2: {} {}", user2.username, user2.email);
    println!("active = {}, sign_in_count = {}", user2.active, user2.sign_in_count);
}

//----------------------------------------------------------------------------------------------------
// 1. Pehle ka tarika (Listing 5-4)
//----------------------------------------------------------------------------------------------------
// Har naam do baar: field ka naam aur variable ka naam.
fn build_user_long(email: String, username: String) -> User {
    User {
        active: true,
        username: username,
        email: email,
        sign_in_count: 1,
    }
}

//----------------------------------------------------------------------------------------------------
// 2. Field init shorthand (Listing 5-5)
//----------------------------------------------------------------------------------------------------
// username aur email ke aage ": value" nahi likha, kyunki variable ka naam field ke naam jaisa hi hai.
// Rust khud samajh leta hai ki email field ko email variable ki value deni hai.
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username, // username: username ke barabar
        email,    // email: email ke barabar
        sign_in_count: 1,
    }
}

/*  Terminal output:

user1: aname a@example.com
user2: bname b@example.com
active = true, sign_in_count = 1

*/