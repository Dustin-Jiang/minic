use koopa::ir::builder::*;
use koopa::ir::*;

use super::symbol::*;

pub struct Ctx<'a> {
    pub decls: SymbolMap,
    pub bb: BasicBlock,
    pub func_data: &'a mut FunctionData,
    pub instrs: Vec<Value>,
}

impl<'a> Ctx<'a> {
    pub fn new(bb: BasicBlock, func_data: &'a mut FunctionData) -> Self {
        Ctx {
            decls: SymbolMap::new(),
            bb,
            func_data,
            instrs: vec![],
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

    /// Execute `f` with an empty instruction list,
    /// then append the generated instructions to
    /// the current basic block **when calling**.
    pub fn with_instrs(&mut self, f: impl FnOnce(&mut Self)) {
        let curr_bb = self.bb;
        let curr_instrs = self.instrs.clone();

        self.instrs = Vec::new();
        f(self);
        self.func_data
            .layout_mut()
            .bb_mut(curr_bb)
            .insts_mut()
            .extend(self.instrs.clone());

        self.instrs = curr_instrs;
    }
}
