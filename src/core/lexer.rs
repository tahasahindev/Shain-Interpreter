use super::token_type::TokenType;
use super::token_type::Token;

pub struct Lexer{
    file:String,
    
}

impl Lexer {
    pub fn new(file:&str) -> Lexer{
        Lexer { file: file.to_string() }
    }

    pub fn tokenize(&self) -> Vec<Token>{
        let mut tokens:Vec<Token> = Vec::new();
        
        let mut current_token:Token;

        let mut file_c:Vec<char> = self.file.chars().collect();

        while file_c.len() > 0 {

            let key:char = file_c[0];

            //İçi Boşsa Geç
            if key == ' '{
                file_c.remove(0);
                continue;
            }
            //Açık Parantez
            else if key == '('{
                current_token = Token{token_type: TokenType::OpenParam,key:key.to_string()};
                tokens.push(current_token);

                file_c.remove(0);
            }
            //Kapalı Parantez
            else if key == ')'{
                current_token = Token{token_type: TokenType::CloseParam,key:key.to_string()};
                tokens.push(current_token);

                file_c.remove(0);
            }
            //İşlem Operatörleri
            else if key == '+' || key == '-' || key == '/' || key == '*'{
                current_token = Token{token_type: TokenType::BinaryOperator,key:key.to_string()};
                tokens.push(current_token);

                file_c.remove(0);
            }
            //Eşittir Operatörü
            else if key == '='{
                current_token = Token{token_type: TokenType::Equals,key:key.to_string()};
                tokens.push(current_token);

                file_c.remove(0);
            }
            //Nokatlı Virgül
            else if key == ';'{
                current_token = Token{token_type: TokenType::EOF,key:key.to_string()};
                tokens.push(current_token);

                file_c.remove(0);
            }
            // Değişken İse
            else if key.is_alphabetic(){
                let mut ident = String::from("");

                while !file_c.is_empty() && file_c[0].is_alphabetic() {
                    ident.push(file_c[0]);

                    file_c.remove(0);
                }
                current_token = Token{token_type: TokenType::Identifier,key:ident};
                tokens.push(current_token);

            }
            // Sayı ise
            else if key.is_numeric(){
                let mut number:String = String::from("");

                while !file_c.is_empty() && file_c[0].is_numeric() {
                    number.push(file_c[0]);

                    file_c.remove(0);
                }

                current_token = Token{token_type: TokenType::Number,key:number};
                tokens.push(current_token);
            }
            // String ise
            else if key == '"'{
                let mut string_word:String = String::from("");

                // " char ını sil
                file_c.remove(0);

                while !file_c.is_empty() && file_c[0] != '"' {
                    string_word.push(file_c[0]);

                    file_c.remove(0);
                }
                // " char ını sil
                file_c.remove(0);

                current_token = Token{token_type: TokenType::String,key:string_word};
                tokens.push(current_token);
            }
            else{
                file_c.remove(0);
            }
        }
        
        return tokens;
        
    }
}

