use koopa::ir::builder_traits::*;
use koopa::ir::*;

use super::stmt::*;
use super::symbol::*;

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

        let mut bb = func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%entry".into()));
        func_data.layout_mut().bbs_mut().extend([bb]);
        self.block.dump(func_data, &mut bb, &mut SymbolMap::new());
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
