mod core;

use core::lexer::Lexer;
use core::token_type::Token;


fn main() {
    let content:String = std::fs::read_to_string("example/test.sha").expect("Dosya Bulunamadı !");
    let lx:Lexer = Lexer::new(&content);
    let tokens:Vec<Token> = lx.tokenize();
    println!("{:?}",tokens);
}
