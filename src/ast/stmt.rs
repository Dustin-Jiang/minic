use koopa::ir::builder_traits::*;
use koopa::ir::*;

use super::GenerateAst;
use super::control::*;
use super::ctx::*;
use super::exp::*;
use super::symbol::*;
use super::variable::*;

#[derive(Debug)]
pub struct Block {
    pub items: Vec<BlockItem>,
}

impl<'ctx> GenerateAst<'ctx> for Block {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        ctx.with_scope(|ctx| {
            for item in &self.items {
                item.dump(program, ctx);
            }
        });
        None
    }
}

#[derive(Debug)]
pub enum BlockItem {
    Decl(Decl),
    Stmt(Stmt),
}

impl<'ctx> GenerateAst<'ctx> for BlockItem {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        match self {
            BlockItem::Decl(decl) => decl.dump(program, ctx),
            BlockItem::Stmt(stmt) => stmt.dump(program, ctx),
        }
    }
}

#[derive(Debug)]
pub enum Stmt {
    Assign(LVal, Exp),
    Exp(Option<Exp>),
    Block(Block),
    Return(Option<Exp>),
    If(If),
    IfElse(IfElse),
    While(While),
    Break(Break),
    Continue(Continue),
}

impl<'ctx> GenerateAst<'ctx> for Stmt {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        match self {
            Stmt::Assign(lval, exp) => {
                let val = exp.dump(program, ctx).unwrap();
                match lval {
                    LVal::Ident(name) => {
                        if let Some(symbol) = ctx.vars().get(name).copied() {
                            match symbol {
                                Symbol::Var(var_id) => {
                                    let store = ctx
                                        .func_ctx()
                                        .func_data(program)
                                        .dfg_mut()
                                        .new_value()
                                        .store(val, var_id);
                                    ctx.func_ctx().push_instrs(program, [store]);
                                }
                                _ => {
                                    panic!("Cannot assign to constant: {}", name);
                                }
                            }
                        } else {
                            panic!("Undefined variable: {}", name);
                        }
                    }
                }
            }
            Stmt::Exp(opt_exp) => {
                if let Some(exp) = opt_exp {
                    exp.dump(program, ctx);
                }
            }
            Stmt::Block(block) => {
                block.dump(program, ctx);
            }
            Stmt::Return(exp) => {
                if let Some(exp) = exp {
                    let value = exp.dump(program, ctx).unwrap();
                    let ret = ctx
                        .func_ctx()
                        .new_value(program)
                        .store(value, ctx.func_ctx().ret_var);
                    let jump = ctx
                        .func_ctx()
                        .new_value(program)
                        .jump(ctx.func_ctx().ret_bb);
                    ctx.func_ctx().push_instrs(program, [ret, jump]);
                }
            }
            Stmt::If(if_stmt) => {
                if_stmt.dump(program, ctx);
            }
            Stmt::IfElse(if_else_stmt) => {
                if_else_stmt.dump(program, ctx);
            }
            Stmt::While(while_stmt) => {
                while_stmt.dump(program, ctx);
            }
            Stmt::Break(break_stmt) => {
                break_stmt.dump(program, ctx);
            }
            Stmt::Continue(continue_stmt) => {
                continue_stmt.dump(program, ctx);
            }
        }
        None
    }
}
