use koopa::ir::{
    builder::{BasicBlockBuilder, LocalBuilder},
    *,
};

use super::symbol::*;

#[derive(Clone, Copy)]
pub(in crate::ast) struct LoopCtx {
    pub entry_bb: BasicBlock,
    pub end_bb: BasicBlock,
}

pub(in crate::ast) struct FuncCtx {
    bb: BasicBlock,
    pub func: Function,
    pub ret_var: Value,
    pub ret_bb: BasicBlock,
    loop_ctx: Option<LoopCtx>,
}

impl FuncCtx {
    pub fn new(bb: BasicBlock, func: Function, ret_var: Value, ret_bb: BasicBlock) -> Self {
        FuncCtx {
            bb,
            func,
            ret_var,
            ret_bb,
            loop_ctx: None,
        }
    }

    pub fn func_data<'a>(&mut self, program: &'a mut Program) -> &'a mut FunctionData {
        program.func_mut(self.func)
    }

    pub fn push_bb(&mut self, bb: BasicBlock) {
        self.bb = bb;
    }

    pub fn push_instrs<I: IntoIterator<Item = Value>>(&mut self, program: &mut Program, instrs: I) {
        self.func_data(program)
            .layout_mut()
            .bb_mut(self.bb)
            .insts_mut()
            .extend(instrs);
    }

    pub fn push_loop(&mut self, loop_ctx: Option<LoopCtx>) -> Option<LoopCtx> {
        let old_loop_ctx = self.loop_ctx.take();
        self.loop_ctx = loop_ctx;
        old_loop_ctx
    }

    pub fn pop_loop(&mut self, old_loop_ctx: Option<LoopCtx>) {
        self.loop_ctx = old_loop_ctx;
    }

    pub fn loop_ctx(&self) -> Option<LoopCtx> {
        self.loop_ctx
    }

    pub fn new_bb(&mut self, program: &mut Program, name: Option<String>) -> BasicBlock {
        let bb = self.func_data(program).dfg_mut().new_bb().basic_block(name);
        program
            .func_mut(self.func)
            .layout_mut()
            .bbs_mut()
            .extend([bb]);
        bb
    }

    pub fn new_value<'p>(&mut self, program: &'p mut Program) -> LocalBuilder<'p> {
        self.func_data(program).dfg_mut().new_value()
    }
}

pub struct Ctx {
    vars: SymbolMap,
    funcs: FuncTable,
    func_ctx: Option<FuncCtx>,
}

impl Ctx {
    pub fn new() -> Self {
        Ctx {
            vars: SymbolMap::new(),
            funcs: FuncTable::new(),
            func_ctx: None,
        }
    }

    pub fn push_scope(&mut self) {
        self.vars.push_scope();
    }

    pub fn pop_scope(&mut self) {
        self.vars.pop_scope();
    }

    pub(in crate::ast) fn push_func(&mut self, func_ctx: FuncCtx) -> Option<FuncCtx> {
        let old_func_ctx = self.func_ctx.take();
        self.func_ctx = Some(func_ctx);
        old_func_ctx
    }

    pub(in crate::ast) fn pop_func(&mut self, func_ctx: Option<FuncCtx>) {
        self.func_ctx = func_ctx;
    }

    pub(in crate::ast) fn func_ctx(&mut self) -> &mut FuncCtx {
        self.func_ctx.as_mut().unwrap()
    }

    pub fn is_global(&self) -> bool {
        self.func_ctx.is_none()
    }

    pub(in crate::ast) fn vars(&self) -> &SymbolMap {
        &self.vars
    }

    pub(in crate::ast) fn new_var(&mut self, name: String, var: Symbol) {
        let is_global = self.is_global();
        if self.vars.get_local(&name).is_some() || (is_global && self.funcs.get(&name).is_some()) {
            panic!("Variable {} is already defined", name);
        }
        self.vars.insert(name, var);
    }

    pub(in crate::ast) fn funcs(&self) -> &FuncTable {
        &self.funcs
    }

    pub(in crate::ast) fn new_func(&mut self, name: String, func: Function) {
        if self.funcs.get(&name).is_some() || self.vars.get(&name).is_some() {
            panic!("Function {} is already defined", name);
        }
        self.funcs.insert(name, func);
    }
}
