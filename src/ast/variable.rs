use koopa::ir::builder::*;
use koopa::ir::*;
use std::vec;

use super::GenerateAst;
use super::ctx::*;
use super::exp::{ConstEval, ConstExp, Exp};
use super::symbol::*;

#[derive(Debug)]
pub enum Decl {
    ConstDecl(ConstDecl),
    VarDecl(VarDecl),
}

impl GenerateAst for Decl {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        match self {
            Decl::ConstDecl(const_decl) => {
                const_decl.dump(ctx);
            }
            Decl::VarDecl(val_decl) => ctx.with_instrs(|ctx| {
                val_decl.dump(ctx);
            }),
        }
        None
    }
}

#[derive(Debug)]
pub struct ConstDecl {
    pub btype: BType,
    pub const_defs: Vec<ConstDef>,
}

impl GenerateAst for ConstDecl {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        for const_def in &self.const_defs {
            const_def.dump(ctx);
        }
        None
    }
}

#[derive(Debug)]
pub struct VarDecl {
    pub btype: BType,
    pub var_defs: Vec<VarDef>,
}

impl GenerateAst for VarDecl {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        for var_def in &self.var_defs {
            var_def.dump(ctx);
        }
        None
    }
}

#[derive(Debug)]
pub struct VarDef {
    pub ident: String,
    pub init_val: Option<InitVal>,
}

impl GenerateAst for VarDef {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        let id = ctx.func_data.dfg_mut().new_value().alloc(Type::get_i32());
        ctx.instrs.push(id);
        ctx.decls.insert(self.ident.clone(), Symbol::Var(id));
        if let Some(init_val) = &self.init_val {
            match init_val {
                InitVal::Exp(exp) => {
                    let val_id = exp.dump(ctx).unwrap();
                    let store = ctx.func_data.dfg_mut().new_value().store(val_id, id);
                    ctx.instrs.push(store);
                }
            }
        }
        None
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

impl GenerateAst for ConstDef {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        let val = self.const_init_val.eval(&ctx.decls);
        ctx.decls.insert(self.ident.clone(), Symbol::Const(val));
        None
    }
}

#[derive(Debug)]
pub enum ConstInitVal {
    ConstExp(ConstExp),
}

impl ConstEval for ConstInitVal {
    fn eval(&self, decls: &SymbolMap) -> i32 {
        match self {
            ConstInitVal::ConstExp(const_exp) => const_exp.eval(decls),
        }
    }
}

#[derive(Debug)]
pub enum LVal {
    Ident(String),
}
