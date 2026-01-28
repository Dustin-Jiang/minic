use koopa::ir::builder_traits::*;
use koopa::ir::*;
use std::collections::HashMap;

pub mod exp;
pub mod variable;
use exp::*;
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
        self.block.dump(func_data);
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
    pub fn dump(&self, func: &mut FunctionData) {
        let block = func.dfg_mut().new_bb().basic_block(Some("%entry".into()));
        func.layout_mut().bbs_mut().extend([block]);

        let mut decls: HashMap<String, i32> = std::collections::HashMap::new();
        for item in &self.items {
            item.dump(func, block, &mut decls);
        }
    }
}

#[derive(Debug)]
pub enum BlockItem {
    Decl(Decl),
    Stmt(Stmt),
}

impl BlockItem {
    pub fn dump(&self, func: &mut FunctionData, bb: BasicBlock, decls: &mut HashMap<String, i32>) {
        match self {
            BlockItem::Decl(decl) => decl.dump(func, decls),
            BlockItem::Stmt(stmt) => stmt.dump(func, bb, decls),
        }
    }
}

#[derive(Debug)]
pub struct Stmt {
    pub exp: Exp,
}

impl Stmt {
    pub fn dump(&self, func: &mut FunctionData, bb: BasicBlock, decls: &HashMap<String, i32>) {
        let mut instrs: Vec<Value> = vec![];
        let res = self.exp.dump(func, &mut instrs, decls);
        let ret = func.dfg_mut().new_value().ret(Some(res));
        instrs.push(ret);
        func.layout_mut().bb_mut(bb).insts_mut().extend(instrs);
    }
}
