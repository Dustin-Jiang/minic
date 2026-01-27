use koopa::ir::builder_traits::*;
use koopa::ir::*;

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
    pub stmt: Stmt,
}

impl Block {
    pub fn dump(&self, func: &mut FunctionData) {
        let block = func.dfg_mut().new_bb().basic_block(Some("%entry".into()));
        func.layout_mut().bbs_mut().extend([block]);
        self.stmt.dump(func, block);
    }
}

#[derive(Debug)]
pub struct Stmt {
    pub num: i32,
}

impl Stmt {
    pub fn dump(&self, func: &mut FunctionData, bb: BasicBlock) {
        let val = func.dfg_mut().new_value().integer(self.num);
        let ret = func.dfg_mut().new_value().ret(Some(val));
        func.layout_mut().bb_mut(bb).insts_mut().extend([ret]);
    }
}
