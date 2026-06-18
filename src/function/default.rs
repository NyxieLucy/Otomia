pub fn create_user(name: String, age: u32, title: String) -> crate::character::user::User {
    let name = if name.is_empty() {
        crate::function::shortcuts::input("Enter your name: ")
    } else {
        name
    };
    
    let age_str = if age == 0 {
        crate::function::shortcuts::input("Enter your age: ")
    } else {
        age.to_string()
    };
    let age = if age_str == "Default" {
        25
    } else {
        age_str.parse::<u32>().expect("Please enter a valid number for age.")
    };
    
    let title = if title.is_empty() {
        crate::function::shortcuts::input("Enter your title: ")
    } else {
        title
    };




    
    crate::character::user::User::new(name, age as i32, title)
}
pub fn display_user(user: &crate::character::user::User) {
    println!("Name: {}", user.name);
    println!("Age: {}", user.age);
    println!("Title: {}", user.title);
}
pub fn choose_weapon (name: String, damage:u32, durability: u32){

}
