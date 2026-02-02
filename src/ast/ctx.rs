use koopa::ir::builder::*;
use koopa::ir::*;

use super::symbol::*;

pub struct Ctx<'a> {
    pub decls: SymbolMap,
    pub bb: BasicBlock,
    pub func_data: &'a mut FunctionData,
    pub ret_val: Value,
    pub ret_bb: BasicBlock,
}

impl<'a> Ctx<'a> {
    pub fn new(
        bb: BasicBlock,
        func_data: &'a mut FunctionData,
        ret_val: Value,
        ret_bb: BasicBlock,
    ) -> Self {
        Ctx {
            decls: SymbolMap::new(),
            bb,
            func_data,
            ret_val,
            ret_bb,
        }
    }

    pub fn with_scope(&mut self, f: impl FnOnce(&mut Self)) {
        self.decls.push_scope();
        f(self);
        self.decls.pop_scope();
    }

    pub fn with_bb(&mut self, bb: BasicBlock, f: impl FnOnce(&mut Self)) {
        let old_bb = self.bb;
        self.bb = bb;
        f(self);
        self.bb = old_bb;
    }

    pub fn push_instrs<I: IntoIterator<Item = Value>>(&mut self, instrs: I) {
        self.func_data
            .layout_mut()
            .bb_mut(self.bb)
            .insts_mut()
            .extend(instrs);
    }
}
