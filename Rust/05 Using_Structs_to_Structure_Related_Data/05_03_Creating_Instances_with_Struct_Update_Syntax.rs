/*
Creating Instances with Struct Update Syntax

• Aksar naya instance chahiye jisme kisi purane instance ki zyada tar values hon aur kuch
  badal jayein. Iske liye struct update syntax hai.
• Listing 5-6: update syntax ke bina, email nayi aur baaki sab values user1 se lete hain.
  Har field khud likhni padti hai.
• Listing 5-7: ..user1 likho. Jo fields explicitly set nahi ki, unhe user1 se wahi values
  mil jati hain. Kam code mein wahi effect.
• ..user1 sabse aakhir mein aana chahiye. Baaki fields kisi bhi order mein likh sakte ho.
• Update syntax mein = assignment jaisa kaam karta hai, matlab data MOVE hota hai.
• user1.username (String) user3 mein move ho gaya, isliye user1 poora use nahi kar sakte.
• user1.email move nahi hui (user3 ko nayi email di), isliye user1.email abhi bhi valid hai.
• Agar email aur username dono nayi String do, toh user1 se sirf active aur sign_in_count
  aate hain. Ye Copy types hain, isliye user1 poora valid rehta hai.
*/

/*
Is lesson mein hum ye cover karenge:

1. Update syntax ke bina naya instance (Listing 5-6)
2. Struct update syntax (..user1) aur move (Listing 5-7)
3. Sirf Copy fields user1 se lena (user1 valid rehta hai)
*/

struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn main() {
    example1_without_update_syntax();
    example2_update_syntax();
    example3_copy_fields_only();
}

// Teen examples mein same user1 chahiye, isliye banane ka code ek jagah rakha hai.
fn new_user1() -> User {
    User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    }
}

fn print_user(label: &str, u: &User) {
    println!(
        "{label}: active = {}, username = {}, email = {}, sign_in_count = {}",
        u.active, u.username, u.email, u.sign_in_count
    );
}

//----------------------------------------------------------------------------------------------------
// 1. Update syntax ke bina (Listing 5-6)
//----------------------------------------------------------------------------------------------------
fn example1_without_update_syntax() {
    let user1 = new_user1();

    // email nayi, baaki sab user1 se. Har field ek-ek karke likhni padi.
    let user2 = User {
        active: user1.active,
        username: user1.username, // String move hui: user1.username ab use nahi kar sakte
        email: String::from("another@example.com"),
        sign_in_count: user1.sign_in_count,
    };

    print_user("user2", &user2);
}

//----------------------------------------------------------------------------------------------------
// 2. Struct update syntax (Listing 5-7)
//----------------------------------------------------------------------------------------------------
fn example2_update_syntax() {
    let user1 = new_user1();

    // ..user1 sabse aakhir mein: baaki fields (active, username, sign_in_count) user1 se.
    let user3 = User {
        email: String::from("another@eample.com"),
        ..user1
    };

    print_user("user3", &user3);

    // username (String) user3 mein move ho gaya, isliye print_user(&user1) ab nahi chalega.
    // Par user1.email move nahi hui thi, isliye wo abhi bhi valid hai.
    println!("user1.email abhi bhi valid hai: {}", user1.email);
}

//----------------------------------------------------------------------------------------------------
// 3. Sirf Copy fields user1 se lena
//----------------------------------------------------------------------------------------------------
fn example3_copy_fields_only() {
    let user1 = new_user1();

    // email aur username dono nayi String hain. user1 se sirf active aur sign_in_count aaye.
    // Dono Copy types hain (copy hote hain, move nahi), isliye user1 poora valid rehta hai.
    let user4 = User {
        username: String::from("newname"),
        email: String::from("new@example.com"),
        ..user1
    };

    print_user("user4", &user4);
    print_user("user1", &user1);
}

/*  Terminal output:

user2: active = true, username = someusername123, email = another@example.com, sign_in_count = 1
user3: active = true, username = someusername123, email = another@eample.com, sign_in_count = 1
user1.email abhi bhi valid hai: someone@example.com
user4: active = true, username = newname, email = new@example.com, sign_in_count = 1
user1: active = true, username = someusername123, email = someone@example.com, sign_in_count = 1

*/