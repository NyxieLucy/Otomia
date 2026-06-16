mod character;
mod function;

fn main() {
    let user = function::default::create_user("".to_string(), 0, "".to_string());
    user.display();
}
