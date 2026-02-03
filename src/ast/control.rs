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

impl<'ctx> GenerateAst<'ctx> for If {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        let cond_value = self.cond_exp.dump(program, ctx).unwrap();

        let then_bb = ctx.func_ctx().new_bb(program, Some("%if_then".into()));
        let end_bb = ctx.func_ctx().new_bb(program, Some("%if_end".into()));

        let branch = ctx
            .func_ctx()
            .new_value(program)
            .branch(cond_value, then_bb, end_bb);
        ctx.func_ctx().push_instrs(program, [branch]);

        ctx.func_ctx().push_bb(then_bb);
        self.then_stmt.dump(program, ctx);

        let jump = ctx.func_ctx().new_value(program).jump(end_bb);
        ctx.func_ctx().push_instrs(program, [jump]);

        ctx.func_ctx().push_bb(end_bb);
        None
    }
}

#[derive(Debug)]
pub struct IfElse {
    pub cond_exp: Exp,
    pub then_stmt: Box<Stmt>,
    pub else_stmt: Box<Stmt>,
}

impl<'ctx> GenerateAst<'ctx> for IfElse {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        let cond_value = self.cond_exp.dump(program, ctx).unwrap();

        let then_bb = ctx.func_ctx().new_bb(program, Some("%if_then".into()));
        let else_bb = ctx.func_ctx().new_bb(program, Some("%if_else".into()));
        let end_bb = ctx.func_ctx().new_bb(program, Some("%if_end".into()));

        let branch = ctx
            .func_ctx()
            .new_value(program)
            .branch(cond_value, then_bb, else_bb);
        ctx.func_ctx().push_instrs(program, [branch]);
        ctx.func_ctx().push_bb(then_bb);
        self.then_stmt.dump(program, ctx);
        let jump = ctx.func_ctx().new_value(program).jump(end_bb);
        ctx.func_ctx().push_instrs(program, [jump]);

        ctx.func_ctx().push_bb(else_bb);
        self.else_stmt.dump(program, ctx);
        let jump = ctx.func_ctx().new_value(program).jump(end_bb);
        ctx.func_ctx().push_instrs(program, [jump]);

        ctx.func_ctx().push_bb(end_bb);

        None
    }
}

#[derive(Debug)]
pub struct While {
    pub cond_exp: Exp,
    pub body_stmt: Box<Stmt>,
}

impl<'ctx> GenerateAst<'ctx> for While {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        let entry_bb = ctx.func_ctx().new_bb(program, Some("%while_entry".into()));
        let body_bb = ctx.func_ctx().new_bb(program, Some("%while_body".into()));
        let end_bb = ctx.func_ctx().new_bb(program, Some("%while_end".into()));

        let jump_entry = ctx.func_ctx().new_value(program).jump(entry_bb);
        ctx.func_ctx().push_instrs(program, [jump_entry]);

        {
            ctx.func_ctx().push_bb(entry_bb);
            let cond_value = self.cond_exp.dump(program, ctx).unwrap();
            let branch = ctx
                .func_ctx()
                .new_value(program)
                .branch(cond_value, body_bb, end_bb);
            ctx.func_ctx().push_instrs(program, [branch]);
        }
        {
            ctx.func_ctx().push_bb(body_bb);
            let old_loop_ctx = ctx.func_ctx().push_loop(Some(LoopCtx { entry_bb, end_bb }));
            self.body_stmt.dump(program, ctx);
            let jump_entry = ctx.func_ctx().new_value(program).jump(entry_bb);
            ctx.func_ctx().push_instrs(program, [jump_entry]);
            ctx.func_ctx().pop_loop(old_loop_ctx);
        }
        ctx.func_ctx().push_bb(end_bb);
        None
    }
}

#[derive(Debug)]
pub struct Break;

impl<'ctx> GenerateAst<'ctx> for Break {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        if let Some(loop_ctx) = ctx.func_ctx().loop_ctx() {
            let jump = ctx.func_ctx().new_value(program).jump(loop_ctx.end_bb);
            ctx.func_ctx().push_instrs(program, [jump]);
        } else {
            panic!("'break' used outside of a loop");
        }
        None
    }
}

#[derive(Debug)]
pub struct Continue;

impl<'ctx> GenerateAst<'ctx> for Continue {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        if let Some(loop_ctx) = ctx.func_ctx().loop_ctx() {
            let jump = ctx.func_ctx().new_value(program).jump(loop_ctx.entry_bb);
            ctx.func_ctx().push_instrs(program, [jump]);
        } else {
            panic!("'continue' used outside of a loop");
        }
        None
    }
}
