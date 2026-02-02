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
            .basic_block(Some("%if_then".into()));
        let end_bb = ctx
            .func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%if_end".into()));
        ctx.func_data
            .layout_mut()
            .bbs_mut()
            .extend([then_bb, end_bb]);

        ctx.with_bb(then_bb, |ctx| {
            self.then_stmt.dump(ctx);
            let jump = ctx.func_data.dfg_mut().new_value().jump(end_bb);
            ctx.push_instrs([jump]);
        });

        let branch = ctx
            .func_data
            .dfg_mut()
            .new_value()
            .branch(cond_value, then_bb, end_bb);

        ctx.push_instrs([branch]);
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
            .basic_block(Some("%if_then".into()));
        let else_bb = ctx
            .func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%if_else".into()));
        let end_bb = ctx
            .func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%if_end".into()));

        ctx.func_data
            .layout_mut()
            .bbs_mut()
            .extend([then_bb, else_bb, end_bb]);

        ctx.with_bb(then_bb, |ctx| {
            self.then_stmt.dump(ctx);
            let jump = ctx.func_data.dfg_mut().new_value().jump(end_bb);
            ctx.push_instrs([jump]);
        });

        ctx.with_bb(else_bb, |ctx| {
            self.else_stmt.dump(ctx);
            let jump = ctx.func_data.dfg_mut().new_value().jump(end_bb);
            ctx.push_instrs([jump]);
        });

        let branch = ctx
            .func_data
            .dfg_mut()
            .new_value()
            .branch(cond_value, then_bb, else_bb);

        ctx.push_instrs([branch]);
        ctx.bb = end_bb;

        None
    }
}

#[derive(Debug)]
pub struct While {
    pub cond_exp: Exp,
    pub body_stmt: Box<Stmt>,
}

impl GenerateAst for While {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        let entry_bb = ctx
            .func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%while_entry".into()));
        let body_bb = ctx
            .func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%while_body".into()));
        let end_bb = ctx
            .func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%while_end".into()));

        ctx.func_data
            .layout_mut()
            .bbs_mut()
            .extend([entry_bb, body_bb, end_bb]);

        let jump_entry = ctx.func_data.dfg_mut().new_value().jump(entry_bb);
        ctx.push_instrs([jump_entry]);

        ctx.with_bb(entry_bb, |ctx| {
            let cond_value = self.cond_exp.dump(ctx).unwrap();
            let branch = ctx
                .func_data
                .dfg_mut()
                .new_value()
                .branch(cond_value, body_bb, end_bb);
            ctx.push_instrs([branch]);
        });

        ctx.with_bb(body_bb, |ctx| {
            ctx.with_loop(entry_bb, end_bb, |ctx| {
                self.body_stmt.dump(ctx);
                let jump_entry = ctx.func_data.dfg_mut().new_value().jump(entry_bb);
                ctx.push_instrs([jump_entry]);
            });
        });

        ctx.bb = end_bb;
        None
    }
}

#[derive(Debug)]
pub struct Break;

impl GenerateAst for Break {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        if let Some(loop_ctx) = ctx.loop_ctx() {
            let jump = ctx.func_data.dfg_mut().new_value().jump(loop_ctx.end_bb);
            ctx.push_instrs([jump]);
        } else {
            panic!("'break' used outside of a loop");
        }
        None
    }
}

#[derive(Debug)]
pub struct Continue;

impl GenerateAst for Continue {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        if let Some(loop_ctx) = ctx.loop_ctx() {
            let jump = ctx.func_data.dfg_mut().new_value().jump(loop_ctx.entry_bb);
            ctx.push_instrs([jump]);
        } else {
            panic!("'continue' used outside of a loop");
        }
        None
    }
}
