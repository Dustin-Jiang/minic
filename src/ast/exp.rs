use koopa::ir::builder_traits::*;
use koopa::ir::*;

use super::GenerateAst;
use super::ctx::*;
use super::symbol::*;
use super::variable::LVal;

#[derive(Debug)]
pub enum Exp {
    LOr(LOrExp),
}

impl GenerateAst for Exp {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        match self {
            Exp::LOr(lor) => lor.dump(ctx),
        }
    }
}

#[derive(Debug)]
pub enum PrimaryExp {
    Number(i32),
    LVal(LVal),
    Exp(Exp),
}

impl GenerateAst for PrimaryExp {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        match self {
            PrimaryExp::Number(num) => {
                let val = ctx.func_data.dfg_mut().new_value().integer(*num);
                return Some(val);
            }
            PrimaryExp::LVal(lval) => match lval {
                LVal::Ident(name) => {
                    if let Some(symbol) = ctx.decls.get(name) {
                        match symbol {
                            Symbol::Const(c) => {
                                return Some(ctx.func_data.dfg_mut().new_value().integer(*c));
                            }
                            Symbol::Var(v) => {
                                let load = ctx.func_data.dfg_mut().new_value().load(*v);
                                ctx.push_instrs([load]);
                                return Some(load);
                            }
                        }
                    } else {
                        panic!("Undefined variable: {}", name);
                    }
                }
            },
            PrimaryExp::Exp(exp) => exp.dump(ctx),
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
}

impl GenerateAst for UnaryExp {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        match self {
            UnaryExp::Primary(primary) => primary.dump(ctx),
            UnaryExp::Unary(op, exp) => {
                let target = exp.dump(ctx).unwrap();
                match op {
                    UnaryOp::Plus => Some(target),
                    UnaryOp::Minus => {
                        let zero = ctx.func_data.dfg_mut().new_value().integer(0);
                        let minus =
                            ctx.func_data
                                .dfg_mut()
                                .new_value()
                                .binary(BinaryOp::Sub, zero, target);
                        ctx.push_instrs([minus]);
                        Some(minus)
                    }
                    UnaryOp::Not => {
                        let zero = ctx.func_data.dfg_mut().new_value().integer(0);
                        let not =
                            ctx.func_data
                                .dfg_mut()
                                .new_value()
                                .binary(BinaryOp::Eq, zero, target);
                        ctx.push_instrs([not]);
                        Some(not)
                    }
                }
            }
        }
    }
}

#[derive(Debug)]
pub enum MulExp {
    UnaryExp(Box<UnaryExp>),
    MulExp(Box<MulExp>, MulOp, Box<UnaryExp>),
}

impl GenerateAst for MulExp {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        match self {
            MulExp::UnaryExp(unary) => unary.dump(ctx),
            MulExp::MulExp(left, op, right) => {
                let lhs = left.dump(ctx).unwrap();
                let rhs = right.dump(ctx).unwrap();
                let mul_value = match op {
                    MulOp::Mul => {
                        ctx.func_data
                            .dfg_mut()
                            .new_value()
                            .binary(BinaryOp::Mul, lhs, rhs)
                    }
                    MulOp::Div => {
                        ctx.func_data
                            .dfg_mut()
                            .new_value()
                            .binary(BinaryOp::Div, lhs, rhs)
                    }
                    MulOp::Mod => {
                        ctx.func_data
                            .dfg_mut()
                            .new_value()
                            .binary(BinaryOp::Mod, lhs, rhs)
                    }
                };
                ctx.push_instrs([mul_value]);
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

impl GenerateAst for AddExp {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        match self {
            AddExp::MulExp(mul) => mul.dump(ctx),
            AddExp::AddExp(left, op, right) => {
                let lhs = left.dump(ctx).unwrap();
                let rhs = right.dump(ctx).unwrap();
                let add_value = match op {
                    AddOp::Plus => {
                        ctx.func_data
                            .dfg_mut()
                            .new_value()
                            .binary(BinaryOp::Add, lhs, rhs)
                    }
                    AddOp::Minus => {
                        ctx.func_data
                            .dfg_mut()
                            .new_value()
                            .binary(BinaryOp::Sub, lhs, rhs)
                    }
                };
                ctx.push_instrs([add_value]);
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

impl GenerateAst for RelExp {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        match self {
            RelExp::AddExp(add) => add.dump(ctx),
            RelExp::RelExp(left, op, right) => {
                let lhs = left.dump(ctx).unwrap();
                let rhs = right.dump(ctx).unwrap();
                let rel_value = match op {
                    RelOp::Lt => ctx
                        .func_data
                        .dfg_mut()
                        .new_value()
                        .binary(BinaryOp::Lt, lhs, rhs),
                    RelOp::Gt => ctx
                        .func_data
                        .dfg_mut()
                        .new_value()
                        .binary(BinaryOp::Gt, lhs, rhs),
                    RelOp::Le => ctx
                        .func_data
                        .dfg_mut()
                        .new_value()
                        .binary(BinaryOp::Le, lhs, rhs),
                    RelOp::Ge => ctx
                        .func_data
                        .dfg_mut()
                        .new_value()
                        .binary(BinaryOp::Ge, lhs, rhs),
                };
                ctx.push_instrs([rel_value]);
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

impl GenerateAst for EqExp {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        match self {
            EqExp::RelExp(rel) => rel.dump(ctx),
            EqExp::EqExp(left, op, right) => {
                let lhs = left.dump(ctx).unwrap();
                let rhs = right.dump(ctx).unwrap();
                let eq_value = match op {
                    EqOp::Eq => ctx
                        .func_data
                        .dfg_mut()
                        .new_value()
                        .binary(BinaryOp::Eq, lhs, rhs),
                    EqOp::Neq => {
                        ctx.func_data
                            .dfg_mut()
                            .new_value()
                            .binary(BinaryOp::NotEq, lhs, rhs)
                    }
                };
                ctx.push_instrs([eq_value]);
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

impl GenerateAst for LAndExp {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        match self {
            LAndExp::EqExp(eq) => eq.dump(ctx),
            LAndExp::LAndExp(left, right) => {
                let lhs = left.dump(ctx).unwrap();
                let rhs = right.dump(ctx).unwrap();

                let zero = ctx.func_data.dfg_mut().new_value().integer(0);
                let left = ctx
                    .func_data
                    .dfg_mut()
                    .new_value()
                    .binary(BinaryOp::NotEq, lhs, zero);
                ctx.push_instrs([left]);

                let right = ctx
                    .func_data
                    .dfg_mut()
                    .new_value()
                    .binary(BinaryOp::NotEq, rhs, zero);
                ctx.push_instrs([right]);

                let land_value =
                    ctx.func_data
                        .dfg_mut()
                        .new_value()
                        .binary(BinaryOp::And, left, right);
                ctx.push_instrs([land_value]);

                Some(land_value)
            }
        }
    }
}

#[derive(Debug)]
pub enum LOrExp {
    LAndExp(Box<LAndExp>),
    LOrExp(Box<LOrExp>, Box<LAndExp>),
}

impl GenerateAst for LOrExp {
    fn dump(&self, ctx: &mut Ctx) -> Option<Value> {
        match self {
            LOrExp::LAndExp(land) => land.dump(ctx),
            LOrExp::LOrExp(left, right) => {
                let lhs = left.dump(ctx).unwrap();
                let rhs = right.dump(ctx).unwrap();
                let lor_value = ctx
                    .func_data
                    .dfg_mut()
                    .new_value()
                    .binary(BinaryOp::Or, lhs, rhs);
                ctx.push_instrs([lor_value]);
                let zero = ctx.func_data.dfg_mut().new_value().integer(0);
                let result =
                    ctx.func_data
                        .dfg_mut()
                        .new_value()
                        .binary(BinaryOp::NotEq, lor_value, zero);
                ctx.push_instrs([result]);
                Some(result)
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
