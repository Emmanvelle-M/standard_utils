use crate::standard_utils;
use crate::utils::loop_q;

pub fn ini_minimal() {

struct Maths {
        x: u32,
        y: u32
}

    let p = ["+", "-", "*", "q"];
   // println!("{}, {}, {}", p[0], p[1], p[2]);
   
let mut z = String::new();
let mut q = String::new();

let mut v = String::new();
    // println!("{:?}", p);
    println!("+ - *");
let v = standard_utils::get_stdin_str(&mut v);

if v == p[3] {
    std::process::exit(0);
}


let mut z = standard_utils::get_stdin_to_u32_method_in(&mut "First number: ", &mut z);

let mut q = standard_utils::get_stdin_to_u32_method_in(&mut "Second number: ", &mut q);

    let o = Maths {
        x: z, 
        y: q,
    };

if v == p[0] {
  let result = o.x + &o.y;
    println!("{result}");
 } else if v == p[1] {
      let result = o.x - &o.y;
    println!("{result}");
 } else if v == p[2] {
          let result = o.x * &o.y;
    println!("{result}");
  }
}