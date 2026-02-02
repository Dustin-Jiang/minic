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

impl GenerateAst for Block {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        ctx.with_scope(|ctx| {
            for item in &self.items {
                item.dump(ctx);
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

impl GenerateAst for BlockItem {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        match self {
            BlockItem::Decl(decl) => decl.dump(ctx),
            BlockItem::Stmt(stmt) => stmt.dump(ctx),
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

impl GenerateAst for Stmt {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        match self {
            Stmt::Assign(lval, exp) => {
                let val = exp.dump(ctx).unwrap();
                match lval {
                    LVal::Ident(name) => {
                        if let Some(symbol) = ctx.decls.get(name) {
                            match symbol {
                                Symbol::Var(var_id) => {
                                    let store =
                                        ctx.func_data.dfg_mut().new_value().store(val, *var_id);
                                    ctx.push_instrs([store]);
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
                    exp.dump(ctx);
                }
            }
            Stmt::Block(block) => {
                block.dump(ctx);
            }
            Stmt::Return(exp) => {
                if let Some(exp) = exp {
                    let value = exp.dump(ctx).unwrap();
                    let ret = ctx
                        .func_data
                        .dfg_mut()
                        .new_value()
                        .store(value, ctx.ret_val);
                    let jump = ctx.func_data.dfg_mut().new_value().jump(ctx.ret_bb);
                    ctx.push_instrs([ret, jump]);
                }
            }
            Stmt::If(if_stmt) => {
                if_stmt.dump(ctx);
            }
            Stmt::IfElse(if_else_stmt) => {
                if_else_stmt.dump(ctx);
            }
            Stmt::While(while_stmt) => {
                while_stmt.dump(ctx);
            }
            Stmt::Break(break_stmt) => {
                break_stmt.dump(ctx);
            }
            Stmt::Continue(continue_stmt) => {
                continue_stmt.dump(ctx);
            }
        }
        None
    }
}
