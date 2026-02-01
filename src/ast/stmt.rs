use koopa::ir::builder_traits::*;
use koopa::ir::*;

use super::control::*;
use super::exp::*;
use super::symbol::*;
use super::variable::*;

#[derive(Debug)]
pub struct Block {
    pub items: Vec<BlockItem>,
}

impl Block {
    pub fn dump(&self, func: &mut FunctionData, bb: &mut BasicBlock, decls: &mut SymbolMap) {
        decls.push_scope();
        for item in &self.items {
            item.dump(func, bb, decls);
        }
        decls.pop_scope();
    }
}

#[derive(Debug)]
pub enum BlockStmt {
    Stmt(Stmt),
    IfElse(IfElse),
}

impl BlockStmt {
    pub fn dump(&self, func: &mut FunctionData, bb: &mut BasicBlock, decls: &mut SymbolMap) {
        let mut instrs: Vec<Value> = vec![];
        let base_bb = *bb;
        match self {
            BlockStmt::Stmt(stmt) => {
                stmt.dump(func, bb, &mut instrs, decls);
            }
            BlockStmt::IfElse(if_else_stmt) => {
                if_else_stmt.dump(func, bb, &mut instrs, decls);
            }
        }
        func.layout_mut().bb_mut(base_bb).insts_mut().extend(instrs);
    }
}

#[derive(Debug)]
pub enum BlockItem {
    Decl(Decl),
    Stmt(BlockStmt),
}

impl BlockItem {
    pub fn dump(&self, func: &mut FunctionData, bb: &mut BasicBlock, decls: &mut SymbolMap) {
        match self {
            BlockItem::Decl(decl) => {
                let instrs = decl.dump(func, decls);
                func.layout_mut().bb_mut(*bb).insts_mut().extend(instrs);
            }
            BlockItem::Stmt(stmt) => stmt.dump(func, bb, decls),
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
}

impl Stmt {
    pub fn dump(
        &self,
        func: &mut FunctionData,
        bb: &mut BasicBlock,
        instrs: &mut Vec<Value>,
        decls: &mut SymbolMap,
    ) {
        match self {
            Stmt::Assign(lval, exp) => {
                let val = exp.dump(func, instrs, decls);
                match lval {
                    LVal::Ident(name) => {
                        if let Some(symbol) = decls.get(name) {
                            match symbol {
                                Symbol::Var(var_id) => {
                                    let store = func.dfg_mut().new_value().store(val, *var_id);
                                    instrs.push(store);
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
                    exp.dump(func, instrs, decls);
                }
            }
            Stmt::Block(block) => {
                block.dump(func, bb, decls);
            }
            Stmt::Return(exp) => {
                let res = if let Some(exp) = exp {
                    Some(exp.dump(func, instrs, decls))
                } else {
                    None
                };
                let ret = func.dfg_mut().new_value().ret(res);
                instrs.push(ret);
            }
            Stmt::If(if_stmt) => {
                if_stmt.dump(func, bb, instrs, decls);
            }
        };
    }
}
