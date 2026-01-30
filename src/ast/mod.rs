use koopa::ir::builder_traits::*;
use koopa::ir::*;

pub mod exp;
pub mod symbol;
pub mod variable;

use exp::*;
use symbol::*;
use variable::*;

#[derive(Debug)]
pub struct CompUnit {
    pub func_def: FuncDef,
}

impl CompUnit {
    pub fn dump(&self) -> Program {
        let mut program = Program::new();
        self.func_def.dump(&mut program);
        program
    }
}

#[derive(Debug)]
pub struct FuncDef {
    pub func_type: FuncType,
    pub ident: String,
    pub block: Block,
}

impl FuncDef {
    fn dump(&self, program: &mut Program) {
        let func = program.new_func(FunctionData::new(
            format!("@{}", self.ident).into(),
            vec![],
            self.func_type.dump(),
        ));
        let func_data = program.func_mut(func);

        let entry_bb = func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%entry".into()));
        func_data.layout_mut().bbs_mut().extend([entry_bb]);
        self.block.dump(func_data, &entry_bb, &mut SymbolMap::new());
    }
}

#[derive(Debug)]
pub enum FuncType {
    Int,
}

impl FuncType {
    pub fn dump(&self) -> Type {
        match self {
            FuncType::Int => Type::get_i32(),
        }
    }
}

#[derive(Debug)]
pub struct Block {
    pub items: Vec<BlockItem>,
}

impl Block {
    pub fn dump(&self, func: &mut FunctionData, bb: &BasicBlock, decls: &mut SymbolMap) {
        decls.push_scope();
        for item in &self.items {
            item.dump(func, bb, decls);
        }
        decls.pop_scope();
    }
}

#[derive(Debug)]
pub enum BlockItem {
    Decl(Decl),
    Stmt(Stmt),
}

impl BlockItem {
    pub fn dump(&self, func: &mut FunctionData, bb: &BasicBlock, decls: &mut SymbolMap) {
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
}

impl Stmt {
    pub fn dump(&self, func: &mut FunctionData, bb: &BasicBlock, decls: &mut SymbolMap) {
        let mut instrs: Vec<Value> = vec![];
        match self {
            Stmt::Assign(lval, exp) => {
                let val = exp.dump(func, &mut instrs, decls);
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
                    exp.dump(func, &mut instrs, decls);
                }
            }
            Stmt::Block(block) => {
                block.dump(func, bb, decls);
            }
            Stmt::Return(exp) => {
                let res = if let Some(exp) = exp {
                    Some(exp.dump(func, &mut instrs, decls))
                } else {
                    None
                };
                let ret = func.dfg_mut().new_value().ret(res);
                instrs.push(ret);
            }
        };
        func.layout_mut().bb_mut(*bb).insts_mut().extend(instrs);
    }
}
