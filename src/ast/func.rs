use koopa::ir::builder_traits::*;
use koopa::ir::*;

use super::GenerateAst;
use super::ctx::*;
use super::stmt::*;

#[derive(Debug)]
pub struct CompUnit {
    pub func_def: FuncDef,
}

impl CompUnit {
    pub fn dump(&self, program: &mut Program, ctx: &mut Ctx) {
        self.func_def.dump(program, ctx);
    }
}

#[derive(Debug)]
pub struct FuncDef {
    pub func_type: FuncType,
    pub ident: String,
    pub block: Block,
}

impl FuncDef {
    fn dump(&self, program: &mut Program, ctx: &mut Ctx) {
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
        let ret_bb = func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%end".into()));

        func_data.layout_mut().bbs_mut().extend([entry_bb, ret_bb]);

        let zero = func_data.dfg_mut().new_value().integer(0);
        let ret_var = func_data.dfg_mut().new_value().alloc(Type::get_i32());
        let store = func_data.dfg_mut().new_value().store(zero, ret_var);
        func_data
            .layout_mut()
            .bb_mut(entry_bb)
            .insts_mut()
            .extend([ret_var, store]);

        let ret_val = func_data.dfg_mut().new_value().load(ret_var);
        let ret = func_data.dfg_mut().new_value().ret(Some(ret_val));
        func_data
            .layout_mut()
            .bb_mut(ret_bb)
            .insts_mut()
            .extend([ret_val, ret]);

        let func_ctx = FuncCtx::new(entry_bb, func, ret_var, ret_bb);
        ctx.with_func(func_ctx, |ctx| {
            self.block.dump(program, ctx);
        })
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
