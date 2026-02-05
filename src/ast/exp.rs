use koopa::ir::builder_traits::*;
use koopa::ir::*;

use super::GenerateAst;
use super::ctx::*;
use super::func::FuncCall;
use super::symbol::*;
use super::variable::LVal;

#[derive(Debug)]
pub enum Exp {
    LOr(LOrExp),
}

impl<'ctx> GenerateAst<'ctx> for Exp {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        match self {
            Exp::LOr(lor) => lor.dump(program, ctx),
        }
    }
}

#[derive(Debug)]
pub enum PrimaryExp {
    Number(i32),
    LVal(LVal),
    Exp(Exp),
}

impl<'ctx> GenerateAst<'ctx> for PrimaryExp {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        match self {
            PrimaryExp::Number(num) => {
                let val = ctx.func_ctx().new_value(program).integer(*num);
                return Some(val);
            }
            PrimaryExp::LVal(lval) => match lval {
                LVal::Ident(name) => {
                    if let Some(symbol) = ctx.vars().get(name).copied() {
                        match symbol {
                            Symbol::Const(c) => {
                                return Some(ctx.func_ctx().new_value(program).integer(c));
                            }
                            Symbol::Var(v) => {
                                let load = ctx.func_ctx().new_value(program).load(v);
                                ctx.func_ctx().push_instrs(program, [load]);
                                return Some(load);
                            }
                        }
                    } else {
                        panic!("Undefined variable: {}", name);
                    }
                }
            },
            PrimaryExp::Exp(exp) => exp.dump(program, ctx),
        }
    }
}

#[derive(Debug)]
pub enum UnaryOp {
    Plus,
    Minus,
    Not,
}

#[derive(Debug)]
pub enum UnaryExp {
    Primary(Box<PrimaryExp>),
    Unary(UnaryOp, Box<UnaryExp>),
    FuncCall(Box<FuncCall>),
}

impl<'ctx> GenerateAst<'ctx> for UnaryExp {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        match self {
            UnaryExp::Primary(primary) => primary.dump(program, ctx),
            UnaryExp::Unary(op, exp) => {
                let target = exp.dump(program, ctx).unwrap();
                let zero = ctx.func_ctx().new_value(program).integer(0);
                let value = match op {
                    UnaryOp::Plus => target,
                    UnaryOp::Minus => {
                        ctx.func_ctx()
                            .new_value(program)
                            .binary(BinaryOp::Sub, zero, target)
                    }
                    UnaryOp::Not => {
                        ctx.func_ctx()
                            .new_value(program)
                            .binary(BinaryOp::Eq, zero, target)
                    }
                };
                ctx.func_ctx().push_instrs(program, [value]);
                Some(value)
            }
            UnaryExp::FuncCall(call) => call.dump(program, ctx),
        }
    }
}

#[derive(Debug)]
pub enum MulExp {
    UnaryExp(Box<UnaryExp>),
    MulExp(Box<MulExp>, MulOp, Box<UnaryExp>),
}

impl<'ctx> GenerateAst<'ctx> for MulExp {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        match self {
            MulExp::UnaryExp(unary) => unary.dump(program, ctx),
            MulExp::MulExp(left, op, right) => {
                let lhs = left.dump(program, ctx).unwrap();
                let rhs = right.dump(program, ctx).unwrap();
                let mul_value = match op {
                    MulOp::Mul => ctx
                        .func_ctx()
                        .new_value(program)
                        .binary(BinaryOp::Mul, lhs, rhs),
                    MulOp::Div => ctx
                        .func_ctx()
                        .new_value(program)
                        .binary(BinaryOp::Div, lhs, rhs),
                    MulOp::Mod => ctx
                        .func_ctx()
                        .new_value(program)
                        .binary(BinaryOp::Mod, lhs, rhs),
                };
                ctx.func_ctx().push_instrs(program, [mul_value]);
                Some(mul_value)
            }
        }
    }
}

#[derive(Debug)]
pub enum MulOp {
    Mul,
    Div,
    Mod,
}

#[derive(Debug)]
pub enum AddExp {
    MulExp(Box<MulExp>),
    AddExp(Box<AddExp>, AddOp, Box<MulExp>),
}

impl<'ctx> GenerateAst<'ctx> for AddExp {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        match self {
            AddExp::MulExp(mul) => mul.dump(program, ctx),
            AddExp::AddExp(left, op, right) => {
                let lhs = left.dump(program, ctx).unwrap();
                let rhs = right.dump(program, ctx).unwrap();
                let add_value = match op {
                    AddOp::Plus => {
                        ctx.func_ctx()
                            .new_value(program)
                            .binary(BinaryOp::Add, lhs, rhs)
                    }
                    AddOp::Minus => {
                        ctx.func_ctx()
                            .new_value(program)
                            .binary(BinaryOp::Sub, lhs, rhs)
                    }
                };
                ctx.func_ctx().push_instrs(program, [add_value]);
                Some(add_value)
            }
        }
    }
}

#[derive(Debug)]
pub enum AddOp {
    Plus,
    Minus,
}

#[derive(Debug)]
pub enum RelExp {
    AddExp(Box<AddExp>),
    RelExp(Box<RelExp>, RelOp, Box<AddExp>),
}

impl<'ctx> GenerateAst<'ctx> for RelExp {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        match self {
            RelExp::AddExp(add) => add.dump(program, ctx),
            RelExp::RelExp(left, op, right) => {
                let lhs = left.dump(program, ctx).unwrap();
                let rhs = right.dump(program, ctx).unwrap();
                let rel_value = match op {
                    RelOp::Lt => ctx
                        .func_ctx()
                        .new_value(program)
                        .binary(BinaryOp::Lt, lhs, rhs),
                    RelOp::Gt => ctx
                        .func_ctx()
                        .new_value(program)
                        .binary(BinaryOp::Gt, lhs, rhs),
                    RelOp::Le => ctx
                        .func_ctx()
                        .new_value(program)
                        .binary(BinaryOp::Le, lhs, rhs),
                    RelOp::Ge => ctx
                        .func_ctx()
                        .new_value(program)
                        .binary(BinaryOp::Ge, lhs, rhs),
                };
                ctx.func_ctx().push_instrs(program, [rel_value]);
                Some(rel_value)
            }
        }
    }
}

#[derive(Debug)]
pub enum RelOp {
    Lt,
    Gt,
    Le,
    Ge,
}

#[derive(Debug)]
pub enum EqExp {
    RelExp(Box<RelExp>),
    EqExp(Box<EqExp>, EqOp, Box<RelExp>),
}

impl<'ctx> GenerateAst<'ctx> for EqExp {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        match self {
            EqExp::RelExp(rel) => rel.dump(program, ctx),
            EqExp::EqExp(left, op, right) => {
                let lhs = left.dump(program, ctx).unwrap();
                let rhs = right.dump(program, ctx).unwrap();
                let eq_value = match op {
                    EqOp::Eq => ctx
                        .func_ctx()
                        .new_value(program)
                        .binary(BinaryOp::Eq, lhs, rhs),
                    EqOp::Neq => {
                        ctx.func_ctx()
                            .new_value(program)
                            .binary(BinaryOp::NotEq, lhs, rhs)
                    }
                };
                ctx.func_ctx().push_instrs(program, [eq_value]);
                Some(eq_value)
            }
        }
    }
}

#[derive(Debug)]
pub enum EqOp {
    Eq,
    Neq,
}

#[derive(Debug)]
pub enum LAndExp {
    EqExp(Box<EqExp>),
    LAndExp(Box<LAndExp>, Box<EqExp>),
}

impl<'ctx> GenerateAst<'ctx> for LAndExp {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        match self {
            LAndExp::EqExp(eq) => eq.dump(program, ctx),
            LAndExp::LAndExp(left, right) => {
                let zero = ctx.func_ctx().new_value(program).integer(0);
                let result = ctx.func_ctx().new_value(program).alloc(Type::get_i32());
                let init_result = ctx.func_ctx().new_value(program).store(zero, result);
                ctx.func_ctx().push_instrs(program, [result, init_result]);

                let lhs = left.dump(program, ctx).unwrap();
                let lhs_cmp = ctx
                    .func_ctx()
                    .new_value(program)
                    .binary(BinaryOp::NotEq, lhs, zero);

                let then_bb = ctx
                    .func_ctx()
                    .new_bb(program, Some("%land_then".to_string()));
                let end_bb = ctx
                    .func_ctx()
                    .new_bb(program, Some("%land_end".to_string()));

                let br_instr = ctx
                    .func_ctx()
                    .new_value(program)
                    .branch(lhs_cmp, then_bb, end_bb);
                ctx.func_ctx().push_instrs(program, [lhs_cmp, br_instr]);

                {
                    ctx.func_ctx().push_bb(then_bb);
                    let rhs = right.dump(program, ctx).unwrap();
                    let rhs_cmp =
                        ctx.func_ctx()
                            .new_value(program)
                            .binary(BinaryOp::NotEq, rhs, zero);
                    let store_result = ctx.func_ctx().new_value(program).store(rhs_cmp, result);
                    let jump = ctx.func_ctx().new_value(program).jump(end_bb);
                    ctx.func_ctx()
                        .push_instrs(program, [rhs_cmp, store_result, jump]);
                }
                {
                    ctx.func_ctx().push_bb(end_bb);
                    let load_result = ctx.func_ctx().new_value(program).load(result);
                    ctx.func_ctx().push_instrs(program, [load_result]);
                    Some(load_result)
                }
            }
        }
    }
}

#[derive(Debug)]
pub enum LOrExp {
    LAndExp(Box<LAndExp>),
    LOrExp(Box<LOrExp>, Box<LAndExp>),
}

impl<'ctx> GenerateAst<'ctx> for LOrExp {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        match self {
            LOrExp::LAndExp(land) => land.dump(program, ctx),
            LOrExp::LOrExp(left, right) => {
                let zero = ctx.func_ctx().new_value(program).integer(0);
                let one = ctx.func_ctx().new_value(program).integer(1);
                let result = ctx.func_ctx().new_value(program).alloc(Type::get_i32());
                let init_result = ctx.func_ctx().new_value(program).store(one, result);
                ctx.func_ctx().push_instrs(program, [result, init_result]);

                let lhs = left.dump(program, ctx).unwrap();
                let lhs_cmp = ctx
                    .func_ctx()
                    .new_value(program)
                    .binary(BinaryOp::Eq, lhs, zero);

                let then_block = ctx
                    .func_ctx()
                    .new_bb(program, Some("%lor_then".to_string()));
                let end_block = ctx.func_ctx().new_bb(program, Some("%lor_end".to_string()));

                let br_instr = ctx
                    .func_ctx()
                    .new_value(program)
                    .branch(lhs_cmp, then_block, end_block);
                ctx.func_ctx().push_instrs(program, [lhs_cmp, br_instr]);

                {
                    ctx.func_ctx().push_bb(then_block);
                    let rhs = right.dump(program, ctx).unwrap();
                    let rhs_cmp =
                        ctx.func_ctx()
                            .new_value(program)
                            .binary(BinaryOp::NotEq, rhs, zero);
                    let store_result = ctx.func_ctx().new_value(program).store(rhs_cmp, result);
                    let jump = ctx.func_ctx().new_value(program).jump(end_block);
                    ctx.func_ctx()
                        .push_instrs(program, [rhs_cmp, store_result, jump]);
                }
                {
                    ctx.func_ctx().push_bb(end_block);
                    let load_result = ctx.func_ctx().new_value(program).load(result);
                    ctx.func_ctx().push_instrs(program, [load_result]);
                    Some(load_result)
                }
            }
        }
    }
}

#[derive(Debug)]
pub enum ConstExp {
    Exp(Exp),
}

pub trait ConstEval {
    fn eval(&self, decls: &SymbolMap) -> i32;
}

impl ConstEval for ConstExp {
    fn eval(&self, decls: &SymbolMap) -> i32 {
        match self {
            ConstExp::Exp(exp) => exp.eval(decls),
        }
    }
}

impl ConstEval for Exp {
    fn eval(&self, decls: &SymbolMap) -> i32 {
        match self {
            Exp::LOr(lor) => lor.eval(decls),
        }
    }
}

impl ConstEval for LOrExp {
    fn eval(&self, decls: &SymbolMap) -> i32 {
        match self {
            LOrExp::LAndExp(land) => land.eval(decls),
            LOrExp::LOrExp(left, right) => {
                let lhs = left.eval(decls);
                let rhs = right.eval(decls);
                if lhs != 0 || rhs != 0 { 1 } else { 0 }
            }
        }
    }
}

impl ConstEval for LAndExp {
    fn eval(&self, decls: &SymbolMap) -> i32 {
        match self {
            LAndExp::EqExp(exp) => exp.eval(decls),
            LAndExp::LAndExp(left, right) => {
                let lhs = left.eval(decls);
                let rhs = right.eval(decls);
                if lhs != 0 && rhs != 0 { 1 } else { 0 }
            }
        }
    }
}

impl ConstEval for EqExp {
    fn eval(&self, decls: &SymbolMap) -> i32 {
        match self {
            EqExp::RelExp(exp) => exp.eval(decls),
            EqExp::EqExp(left, op, right) => {
                let lhs = left.eval(decls);
                let rhs = right.eval(decls);
                match op {
                    EqOp::Eq => {
                        if lhs == rhs {
                            1
                        } else {
                            0
                        }
                    }
                    EqOp::Neq => {
                        if lhs != rhs {
                            1
                        } else {
                            0
                        }
                    }
                }
            }
        }
    }
}

impl ConstEval for RelExp {
    fn eval(&self, decls: &SymbolMap) -> i32 {
        match self {
            RelExp::AddExp(exp) => exp.eval(decls),
            RelExp::RelExp(left, op, right) => {
                let lhs = left.eval(decls);
                let rhs = right.eval(decls);
                match op {
                    RelOp::Lt => {
                        if lhs < rhs {
                            1
                        } else {
                            0
                        }
                    }
                    RelOp::Gt => {
                        if lhs > rhs {
                            1
                        } else {
                            0
                        }
                    }
                    RelOp::Le => {
                        if lhs <= rhs {
                            1
                        } else {
                            0
                        }
                    }
                    RelOp::Ge => {
                        if lhs >= rhs {
                            1
                        } else {
                            0
                        }
                    }
                }
            }
        }
    }
}

impl ConstEval for AddExp {
    fn eval(&self, decls: &SymbolMap) -> i32 {
        match self {
            AddExp::MulExp(exp) => exp.eval(decls),
            AddExp::AddExp(left, op, right) => {
                let lhs = left.eval(decls);
                let rhs = right.eval(decls);
                match op {
                    AddOp::Plus => lhs + rhs,
                    AddOp::Minus => lhs - rhs,
                }
            }
        }
    }
}

impl ConstEval for MulExp {
    fn eval(&self, decls: &SymbolMap) -> i32 {
        match self {
            MulExp::UnaryExp(exp) => exp.eval(decls),
            MulExp::MulExp(left, op, right) => {
                let lhs = left.eval(decls);
                let rhs = right.eval(decls);
                match op {
                    MulOp::Mul => lhs * rhs,
                    MulOp::Div => lhs / rhs,
                    MulOp::Mod => lhs % rhs,
                }
            }
        }
    }
}

impl ConstEval for UnaryExp {
    fn eval(&self, decls: &SymbolMap) -> i32 {
        match self {
            UnaryExp::Primary(primary) => primary.eval(decls),
            UnaryExp::FuncCall(call) => {
                unimplemented!(
                    "Function calls cannot be evaluated as constants: {:?}",
                    call
                );
            }
            UnaryExp::Unary(op, exp) => {
                let val = exp.eval(decls);
                match op {
                    UnaryOp::Plus => val,
                    UnaryOp::Minus => -val,
                    UnaryOp::Not => {
                        if val == 0 {
                            1
                        } else {
                            0
                        }
                    }
                }
            }
        }
    }
}

impl ConstEval for PrimaryExp {
    fn eval(&self, decls: &SymbolMap) -> i32 {
        match self {
            PrimaryExp::Number(num) => *num,
            PrimaryExp::LVal(lval) => {
                // panic!("LVal cannot be evaluated as a constant");
                match lval {
                    LVal::Ident(name) => {
                        if let Some(symbol) = decls.get(name) {
                            match symbol {
                                Symbol::Const(c) => *c,
                                Symbol::Var(_) => {
                                    panic!("Variable {} cannot be evaluated as a constant", name);
                                }
                            }
                        } else {
                            panic!("Undefined variable: {}", name);
                        }
                    }
                }
            }
            PrimaryExp::Exp(exp) => exp.eval(decls),
        }
    }
}
