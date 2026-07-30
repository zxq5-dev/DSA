use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use egui_code_editor::{Patch, Syntax};

pub trait SyntaxFrom {
    fn from_file(f: &Path) -> Option<Syntax>;
}

impl SyntaxFrom for Syntax {
    fn from_file(f: &Path) -> Option<Syntax> {
        match f.extension()?.to_str()? {
            "dsa" => Some(dsa()),
            "dsc" => Some(dsc()),
            _ => None,
        }
    }
}

pub fn dsa() -> Syntax {
    Syntax {
        word_start: BTreeSet::new(),
        quotes: BTreeSet::from(['"', '\'']),
        language: "Assembly",
        case_sensitive: false,
        comment: "//",
        comment_multiline: ["/*", "*/"],
        hyperlinks: BTreeSet::from(["HTTP", "HTTPS"]),
        keywords: BTreeSet::from([
            "NOP", "MOV", "CMOV", "LDB", "LDBS", "LDH", "LDHS", "LDW", "STB", "STH", "STW", "LLI",
            "LUI", "LWI", "JMP", "JNZ", "JEZ", "JNC", "JIC", "IEQ", "INE", "IGE", "IGT", "ILE",
            "ILT", "SHL", "SHR", "ADD", "SUB", "AND", "OR", "NOT", "XOR", "NAND", "NOR", "XNOR",
            "IRET", "RET", "CALL", "INT", "PUSH", "POP", "HLT",
        ]),
        types: BTreeSet::from(["DB", "DW", "DH", "RESB", "RESH", "RESW", "INCLUDE"]),
        special: BTreeSet::from([
            "RG0", "RG1", "RG2", "RG3", "RG4", "RG5", "RG6", "RG7", "RG8", "RG9", "RGA", "RGB",
            "RGC", "RGD", "RGE", "RGF", "ACC", "SPR", "BPR", "IDR", "MMR", "ZERO", "PCX", "STS",
            "CIR",
        ]),
        patch: Patch::default(),
    }
}

pub fn dsc() -> Syntax {
    Syntax {
        word_start: BTreeSet::from(['_']),
        quotes: BTreeSet::from(['"', '\'', '`']),
        language: "Damn Simple Code",
        case_sensitive: false,
        comment: "//",
        comment_multiline: ["/*", "*/"],
        hyperlinks: BTreeSet::from(["HTTP", "HTTPS"]),
        keywords: BTreeSet::from([
            "INCLUDE", "FN", "LET", "CONST", "STATIC", "IF", "ELSE", "WHILE", "FOR", "BREAK",
            "CONTINUE", "LOOP", "RETURN", "CLASS", "DEFER", "PUB", "CONST",
        ]),
        types: BTreeSet::from([
            "U32", "U16", "U8", "I32", "I16", "I8", "STR", "CHAR", "BOOL", "VOID",
        ]),
        special: BTreeSet::from([
            ",", ";", ".", ":", "=", "+", "-", "*", "/", "%", "&", "|", "^", "~", "!", "?", "<",
            ">", "<<", ">>", "==", "!=", "<=", ">=", "&&", "||",
        ]),
        patch: Patch::default(),
    }
}
