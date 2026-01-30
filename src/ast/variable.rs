use koopa::ir::builder::*;
use koopa::ir::*;
use std::collections::HashMap;
use std::vec;

use crate::ast::Symbol;
use crate::ast::exp::{ConstEval, ConstExp, Exp};

#[derive(Debug)]
pub enum Decl {
    ConstDecl(ConstDecl),
    VarDecl(VarDecl),
}

impl Decl {
    pub fn dump(&self, func: &mut FunctionData, decls: &mut HashMap<String, Symbol>) -> Vec<Value> {
        match self {
            Decl::ConstDecl(const_decl) => {
                const_decl.dump(func, decls);
                vec![]
            }
            Decl::VarDecl(val_decl) => val_decl.dump(func, decls),
        }
    }
}

#[derive(Debug)]
pub struct ConstDecl {
    pub btype: BType,
    pub const_defs: Vec<ConstDef>,
}

impl ConstDecl {
    pub fn dump(&self, func: &mut FunctionData, decls: &mut HashMap<String, Symbol>) {
        for const_def in &self.const_defs {
            const_def.dump(func, decls);
        }
    }
}

#[derive(Debug)]
pub struct VarDecl {
    pub btype: BType,
    pub var_defs: Vec<VarDef>,
}

impl VarDecl {
    pub fn dump(&self, func: &mut FunctionData, decls: &mut HashMap<String, Symbol>) -> Vec<Value> {
        let mut instrs: Vec<Value> = vec![];
        for var_def in &self.var_defs {
            instrs.extend(var_def.dump(func, decls));
        }
        return instrs;
    }
}

#[derive(Debug)]
pub struct VarDef {
    pub ident: String,
    pub init_val: Option<InitVal>,
}

impl VarDef {
    pub fn dump(&self, func: &mut FunctionData, decls: &mut HashMap<String, Symbol>) -> Vec<Value> {
        let mut instrs: Vec<Value> = vec![];
        let id = func.dfg_mut().new_value().alloc(Type::get_i32());
        instrs.push(id);
        decls.insert(self.ident.clone(), Symbol::Var(id));
        if let Some(init_val) = &self.init_val {
            match init_val {
                InitVal::Exp(exp) => {
                    let val_id = exp.dump(func, &mut instrs, decls);
                    let store = func.dfg_mut().new_value().store(val_id, id);
                    instrs.push(store);
                }
            }
        }
        return instrs;
    }
}

#[derive(Debug)]
pub enum InitVal {
    Exp(Exp),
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
    pub fn dump(&self, func: &mut FunctionData, decls: &mut HashMap<String, Symbol>) {
        let val = self.const_init_val.eval(decls);
        decls.insert(self.ident.clone(), Symbol::Const(val));
    }
}

#[derive(Debug)]
pub enum ConstInitVal {
    ConstExp(ConstExp),
}

impl ConstEval for ConstInitVal {
    fn eval(&self, decls: &HashMap<String, Symbol>) -> i32 {
        match self {
            ConstInitVal::ConstExp(const_exp) => const_exp.eval(decls),
        }
    }
}

#[derive(Debug)]
pub enum LVal {
    Ident(String),
}
