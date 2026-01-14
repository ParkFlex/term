use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub enum TermType {
    Entry, Exit
}

#[derive(Deserialize, Clone)]
pub struct TermConfig {
    pub base_url: String,
    pub public_url: String,
    pub term_type: TermType,
    pub size: u32
}

impl ToString for TermType {
    fn to_string(&self) -> String {
        match self {
            TermType::Exit =>  "exit",
            TermType::Entry => "entry",
        }.into()
    }
}
