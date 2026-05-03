pub fn reverse(input: &str) -> String {

    //input.parse().unwrap() String::from(input) // input.into()
    //let mut  reversed = String::new();
   // &mut str::Iterator &mut String::Iterator
    let rev = input.chars().rev().collect::<String>();
    //println!("{:?}", rev);
   // println(rev);
    return rev;

}

pub fn reverse2(input: &str) -> String {
    input.chars().rev().collect()
}
use unicode_segmentation::UnicodeSegmentation;

pub fn reverse3(input: &str) -> String {
    input.graphemes(true).rev().collect()
}

extern crate unicode_segmentation;

use unicode_segmentation::UnicodeSegmentation;

pub fn reverse4(input: &str) -> String {
    input.graphemes(true).rev().collect()
}
pub fn reverse4(input: &str) -> String {
    let mut output = String::new();
    for char in input.chars().rev() {
        output.push(char);
    }
//for x in return input.chars {
// };
//  .chars().reverse().to_string()
// text = "foo\nbar\n\r\nbaz";
//let mut lines = text.lines();
// todo!("Write a function to reverse {input}");
 //   let mut numbers = vec![1, 2, 3, 4, 5];

    // Iterate through the vector in reverse and modify each element
//    for num in numbers.iter_mut().rev()



    // https://doc.rust-lang.org/std/primitive.str.html
// https://doc.rust-lang.org/std/string/
// https://doc.rust-lang.org/stable/rust-by-example/std/str.html?highlight=stri#strings