mod function;// could also write 
use  function::open_store ;
//main() function is the entry point of any code to run ... 
fn main() {
    println!("Hello, world!");// simple printing hello world using println macro 
    // we will learn about the macros later what they actually are and what purpose 
    // they serve 


    //refer the function.rs from here ....
    open_store(String::from("Musafir Cafe"));
}
