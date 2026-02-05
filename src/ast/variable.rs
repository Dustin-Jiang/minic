use std::fmt::format;

use koopa::ir::builder::*;
use koopa::ir::*;

use super::GenerateAst;
use super::ctx::*;
use super::exp::{ConstEval, ConstExp, Exp};
use super::symbol::*;

#[derive(Debug)]
pub enum Decl {
    ConstDecl(ConstDecl),
    VarDecl(VarDecl),
}

impl<'ctx> GenerateAst<'ctx> for Decl {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        match self {
            Decl::ConstDecl(const_decl) => const_decl.dump(program, ctx),
            Decl::VarDecl(val_decl) => val_decl.dump(program, ctx),
        };
        None
    }
}

#[derive(Debug)]
pub struct ConstDecl {
    pub btype: VarType,
    pub const_defs: Vec<ConstDef>,
}

impl<'ctx> GenerateAst<'ctx> for ConstDecl {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        for const_def in &self.const_defs {
            const_def.dump(program, ctx);
        }
        None
    }
}

#[derive(Debug)]
pub struct VarDecl {
    pub btype: VarType,
    pub var_defs: Vec<VarDef>,
}

impl<'ctx> GenerateAst<'ctx> for VarDecl {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        for var_def in &self.var_defs {
            if ctx.is_global() {
                let init_val = match &var_def.init_val {
                    Some(InitVal::Exp(exp)) => {
                        let init_val = exp.eval(&ctx.vars());
                        program.new_value().integer(init_val)
                    }
                    None => program.new_value().zero_init(self.btype.dump()),
                };
                let value = program.new_value().global_alloc(init_val);
                program.set_value_name(value, Some(format!("@{}", var_def.ident)));
                ctx.new_var(var_def.ident.clone(), Symbol::Var(value));
            } else {
                let id = ctx.func_ctx().new_value(program).alloc(Type::get_i32());
                ctx.func_ctx().push_instrs(program, [id]);
                ctx.new_var(var_def.ident.clone(), Symbol::Var(id));
                if let Some(init_val) = &var_def.init_val {
                    match init_val {
                        InitVal::Exp(exp) => {
                            let val_id = exp.dump(program, ctx).unwrap();
                            let store = ctx.func_ctx().new_value(program).store(val_id, id);
                            ctx.func_ctx().push_instrs(program, [store]);
                        }
                    }
                }
            }
        }
        None
    }
}

#[derive(Debug)]
pub struct VarDef {
    pub ident: String,
    pub init_val: Option<InitVal>,
}

#[derive(Debug)]
pub enum InitVal {
    Exp(Exp),
}

#[derive(Debug)]
pub enum VarType {
    Int,
    Void,
}

impl VarType {
    pub fn dump(&self) -> Type {
        match self {
            VarType::Int => Type::get_i32(),
            VarType::Void => Type::get_unit(),
        }
    }
}

#[derive(Debug)]
pub struct ConstDef {
    pub ident: String,
    pub const_init_val: ConstInitVal,
}

impl<'ctx> GenerateAst<'ctx> for ConstDef {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        let val = self.const_init_val.eval(&ctx.vars());
        ctx.new_var(self.ident.clone(), Symbol::Const(val));
        if ctx.is_global() {
            let value = program.new_value().integer(val);
            program.new_value().global_alloc(value);
            program.set_value_name(value, Some(format!("@{}", self.ident)));
        }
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
