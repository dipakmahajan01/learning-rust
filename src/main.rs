fn main() {
    println!("Hello, world!"); //macro 000
    println!("{}",sum(10,12)); //macro 000
    println!("{}" , is_even(10))
}
//number
fn sum(a:u32, b:u32)->u32{
    return a+b
}
//boolean
fn is_even(a:u32)->bool{
   return a%3 == 5
}

