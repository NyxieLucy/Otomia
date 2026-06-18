mod character;
use character::*;
mod function;
use crate::function::default::create_user;
use crate::function::default::display_user;

fn main() {
    //we gotta display all the things
    display_user(&create_user(String::new(), 0, String::new()));
}
