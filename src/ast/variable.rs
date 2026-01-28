use koopa::ir::*;
use std::collections::HashMap;

use crate::ast::exp::ConstEval;

use super::exp::ConstExp;

#[derive(Debug)]
pub enum Decl {
    ConstDecl(ConstDecl),
}

impl Decl {
    pub fn dump(&self, func: &mut FunctionData, decls: &mut HashMap<String, i32>) {
        match self {
            Decl::ConstDecl(const_decl) => {
                const_decl.dump(func, decls);
            }
        }
    }
}

#[derive(Debug)]
pub struct ConstDecl {
    pub btype: BType,
    pub const_defs: Vec<ConstDef>,
}

impl ConstDecl {
    pub fn dump(&self, func: &mut FunctionData, decls: &mut HashMap<String, i32>) {
        for const_def in &self.const_defs {
            const_def.dump(func, decls);
        }
    }
}

#[derive(Debug)]
pub enum BType {
    Int,
}

#[derive(Debug)]
pub struct ConstDef {
    pub ident: String,
    pub const_init_val: ConstInitVal,
}

impl ConstDef {
    pub fn dump(&self, func: &mut FunctionData, decls: &mut HashMap<String, i32>) {
        let val = self.const_init_val.eval();
        decls.insert(self.ident.clone(), val);
    }
}

#[derive(Debug)]
pub enum ConstInitVal {
    ConstExp(ConstExp),
}

impl ConstEval for ConstInitVal {
    fn eval(&self) -> i32 {
        match self {
            ConstInitVal::ConstExp(const_exp) => const_exp.eval(),
        }
    }
}

#[derive(Debug)]
pub enum LVal {
    Ident(String),
}
