use from_user;

fn main(){
    println!("This is Test Code to check the from user repository.\n firstly we will test the single line input.");
    single_line_input();
}
fn single_line_input(){
    println!("Enter a Single Line Test (enter will submit):");
    let input_variable = from_user::single_line();
    println!("You entered : {}", input_variable);
    println!("Now We will test Numerical Input.");
    numerical_input();
}
fn numerical_input(){
    println!("Enter a Number (int32) : ");
    let input_variable = from_user::number();
    println!("You entered : {}", input_variable);
}