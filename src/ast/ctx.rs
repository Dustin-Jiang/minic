use koopa::ir::*;

use super::symbol::*;

#[derive(Clone, Copy)]
pub(in crate::ast) struct LoopCtx {
    pub entry_bb: BasicBlock,
    pub end_bb: BasicBlock,
}

pub struct Ctx<'a> {
    pub decls: SymbolMap,
    pub bb: BasicBlock,
    pub func_data: &'a mut FunctionData,
    pub ret_val: Value,
    pub ret_bb: BasicBlock,
    loop_ctx: Option<LoopCtx>,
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
            loop_ctx: None,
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

    pub fn with_loop(
        &mut self,
        entry_bb: BasicBlock,
        end_bb: BasicBlock,
        f: impl FnOnce(&mut Self),
    ) {
        let old_loop_ctx = self.loop_ctx.take();
        self.loop_ctx = Some(LoopCtx { entry_bb, end_bb });
        f(self);
        self.loop_ctx = old_loop_ctx;
    }

    pub fn loop_ctx(&self) -> Option<LoopCtx> {
        self.loop_ctx
    }
}
