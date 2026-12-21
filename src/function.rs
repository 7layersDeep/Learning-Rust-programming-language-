// here we will be focusing on functions in Rust programming language . 
// this is a moodule in our code base and we should use:  mod function;  in main so 
// that we could use the functions in here 
pub fn open_store(s : String) {
    println!("Welcome to {}!...",s);
}//pub is for visibility that it could be accessed publically , 
//s is a prameter that will be passed as argument to this fuction when running ... here say 
// we have got argument "Musafir Cafe"

pub fn square(num : &i32 )-> i32 {
    // this is the example of explicit return , where we are explicitely returning 
    // some value 
    return num * num ; 
}

// now let's see how value is returned implicitely .

pub fn cube(num : &i32 ) -> i32 {
    let cube : i32 = num * num * num ; 
    cube 
    //this is implicitly returned .
}
/* 
    note that there is a unit return type too , which is considered when there is 
    no implicit or explicit return ... 
    What it technically does is returning an empty tuple 
    say...a tuple with value is like   let tup : (i32 , char , f32 ) = (3,'c', 3.6);
    and an empty tuple looks like let tup = ();
    and this is the default return type for any function
    therefore we could write function with unit type return 
    fn unit_return() -> () {
    
    }
*/