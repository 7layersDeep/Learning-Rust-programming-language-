mod function;// could also write 
use  function::open_store ;
use function::square ; 
use function::cube ; 
//main() function is the entry point of any code to run ... 
fn main() {
    println!("Hello, world!");// simple printing hello world using println macro 
    // we will learn about the macros later what they actually are and what purpose 
    // they serve 


    //refer the function.rs from here ....
    open_store(String::from("Musafir Cafe"));
    let  a : i32 = 7 ; 
    let square : i32 = square(&a ); 
    let cube : i32 = cube(&a); 
    println!("Square of {a} is {square}");
    println!("cube of {a} is {cube}");
    

    //let's see how we could write block functions to our code .
    // what it means is adding a seperate block..with respective scope 
    fn block(){
        let multiplier = 3 ; 

        let calculation = {
            // this is the block , one thing to note that as it is under the scope 
            // of the block() function itself , it could access the multiplier variable 
            //this could be useful in many ways while implementing a nested another block 
            // of seperate functionality to our funciton ... say it like a helping function 
            // within a funciton 
            multiplier * 6 
        } ; // we have to give semicolon as we are declaring and initializing a variable 
        println!("Three times six is : {calculation}");
    }

    block() ; 
}
