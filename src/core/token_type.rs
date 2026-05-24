#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    //Literal Types
    //Null,
    Number,
    Identifier,
    String,

    //Keywords
    //Let,

    //Grouping * Operators
    BinaryOperator,
    Equals,
    OpenParam,
    CloseParam,
    EOF
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token{
    pub token_type:TokenType,
    pub key:String
}