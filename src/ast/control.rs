use koopa::ir::builder_traits::*;
use koopa::ir::*;

use super::exp::*;
use super::stmt::*;
use super::symbol::*;

#[derive(Debug)]
pub struct If {
    pub cond_exp: Exp,
    pub then_stmt: Box<Stmt>,
}

impl If {
    pub fn dump(
        &self,
        func: &mut FunctionData,
        bb: &mut BasicBlock,
        instrs: &mut Vec<Value>,
        decls: &mut SymbolMap,
    ) {
        let cond_value = self.cond_exp.dump(func, instrs, decls);

        let mut then_bb = func.dfg_mut().new_bb().basic_block(Some("%then".into()));
        let end_bb = func.dfg_mut().new_bb().basic_block(Some("%end".into()));
        func.layout_mut().bbs_mut().extend([then_bb, end_bb]);

        let mut then_instrs: Vec<Value> = vec![];
        self.then_stmt
            .dump(func, &mut then_bb, &mut then_instrs, decls);

        let jump = func.dfg_mut().new_value().jump(end_bb);
        then_instrs.push(jump);
        func.layout_mut()
            .bb_mut(then_bb)
            .insts_mut()
            .extend(then_instrs);

        let branch = func
            .dfg_mut()
            .new_value()
            .branch(cond_value, then_bb, end_bb);

        instrs.push(branch);
        *bb = end_bb;
    }
}

#[derive(Debug)]
pub struct IfElse {
    pub cond_exp: Exp,
    pub then_stmt: Box<Stmt>,
    pub else_stmt: Box<Stmt>,
}

impl IfElse {
    pub fn dump(
        &self,
        func: &mut FunctionData,
        bb: &mut BasicBlock,
        instrs: &mut Vec<Value>,
        decls: &mut SymbolMap,
    ) {
        let cond_value = self.cond_exp.dump(func, instrs, decls);

        let mut then_bb = func.dfg_mut().new_bb().basic_block(Some("%then".into()));
        let mut else_bb = func.dfg_mut().new_bb().basic_block(Some("%else".into()));
        let end_bb = func.dfg_mut().new_bb().basic_block(Some("%end".into()));

        let mut then_instrs: Vec<Value> = vec![];
        let mut else_instrs: Vec<Value> = vec![];

        func.layout_mut()
            .bbs_mut()
            .extend([then_bb, else_bb, end_bb]);

        self.then_stmt
            .dump(func, &mut then_bb, &mut then_instrs, decls);
        self.else_stmt
            .dump(func, &mut else_bb, &mut else_instrs, decls);

        let branch = func
            .dfg_mut()
            .new_value()
            .branch(cond_value, then_bb, else_bb);

        let jump = func.dfg_mut().new_value().jump(end_bb);

        then_instrs.push(jump);
        func.layout_mut()
            .bb_mut(then_bb)
            .insts_mut()
            .extend(then_instrs);

        else_instrs.push(jump);
        func.layout_mut()
            .bb_mut(else_bb)
            .insts_mut()
            .extend(else_instrs);

        instrs.push(branch);
        *bb = end_bb;
    }
}
