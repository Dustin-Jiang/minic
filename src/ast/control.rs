use koopa::ir::builder_traits::*;
use koopa::ir::*;

use super::GenerateAst;
use super::ctx::*;
use super::exp::*;
use super::stmt::*;

#[derive(Debug)]
pub struct If {
    pub cond_exp: Exp,
    pub then_stmt: Box<Stmt>,
}

impl GenerateAst for If {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        let cond_value = self.cond_exp.dump(ctx).unwrap();

        let then_bb = ctx
            .func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%then".into()));
        let end_bb = ctx
            .func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%end".into()));
        ctx.func_data
            .layout_mut()
            .bbs_mut()
            .extend([then_bb, end_bb]);

        ctx.with_bb(then_bb, |ctx| {
            ctx.with_instrs(|ctx| {
                self.then_stmt.dump(ctx);
                let jump = ctx.func_data.dfg_mut().new_value().jump(end_bb);
                ctx.instrs.push(jump);
            });
        });

        let branch = ctx
            .func_data
            .dfg_mut()
            .new_value()
            .branch(cond_value, then_bb, end_bb);

        ctx.instrs.push(branch);
        ctx.bb = end_bb;

        None
    }
}

#[derive(Debug)]
pub struct IfElse {
    pub cond_exp: Exp,
    pub then_stmt: Box<Stmt>,
    pub else_stmt: Box<Stmt>,
}

impl GenerateAst for IfElse {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        let cond_value = self.cond_exp.dump(ctx).unwrap();

        let then_bb = ctx
            .func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%then".into()));
        let else_bb = ctx
            .func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%else".into()));
        let end_bb = ctx
            .func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%end".into()));

        ctx.func_data
            .layout_mut()
            .bbs_mut()
            .extend([then_bb, else_bb, end_bb]);

        ctx.with_bb(then_bb, |ctx| {
            ctx.with_instrs(|ctx| {
                self.then_stmt.dump(ctx);
                let jump = ctx.func_data.dfg_mut().new_value().jump(end_bb);
                ctx.instrs.push(jump);
            });
        });

        ctx.with_bb(else_bb, |ctx| {
            ctx.with_instrs(|ctx| {
                self.else_stmt.dump(ctx);
                let jump = ctx.func_data.dfg_mut().new_value().jump(end_bb);
                ctx.instrs.push(jump);
            });
        });

        let branch = ctx
            .func_data
            .dfg_mut()
            .new_value()
            .branch(cond_value, then_bb, else_bb);

        ctx.instrs.push(branch);
        ctx.bb = end_bb;

        None
    }
}
