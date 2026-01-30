use koopa::ir::builder_traits::*;
use koopa::ir::*;
use std::collections::HashMap;

use crate::ast::Symbol;
use crate::ast::variable::LVal;

#[derive(Debug)]
pub enum Exp {
    LOr(LOrExp),
}

impl Exp {
    pub fn dump(
        &self,
        func: &mut FunctionData,
        instrs: &mut Vec<Value>,
        decls: &HashMap<String, Symbol>,
    ) -> Value {
        match self {
            Exp::LOr(lor) => lor.dump(func, instrs, decls),
        }
    }
}

#[derive(Debug)]
pub enum PrimaryExp {
    Number(i32),
    LVal(LVal),
    Exp(Exp),
}

impl PrimaryExp {
    pub fn dump(
        &self,
        func: &mut FunctionData,
        instrs: &mut Vec<Value>,
        decls: &HashMap<String, Symbol>,
    ) -> Value {
        match self {
            PrimaryExp::Number(num) => {
                let val = func.dfg_mut().new_value().integer(*num);
                return val;
            }
            PrimaryExp::LVal(lval) => match lval {
                LVal::Ident(name) => {
                    if decls.contains_key(name) {
                        match decls.get(name).unwrap() {
                            Symbol::Const(c) => return func.dfg_mut().new_value().integer(*c),
                            Symbol::Var(v) => {
                                let load = func.dfg_mut().new_value().load(*v);
                                instrs.push(load);
                                return load;
                            }
                        }
                    } else {
                        panic!("Undefined variable: {}", name);
                    }
                }
            },
            PrimaryExp::Exp(exp) => exp.dump(func, instrs, decls),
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

impl UnaryExp {
    pub fn dump(
        &self,
        func: &mut FunctionData,
        instrs: &mut Vec<Value>,
        decls: &HashMap<String, Symbol>,
    ) -> Value {
        match self {
            UnaryExp::Primary(primary) => primary.dump(func, instrs, decls),
            UnaryExp::Unary(op, exp) => {
                let target = exp.dump(func, instrs, decls);
                match op {
                    UnaryOp::Plus => target,
                    UnaryOp::Minus => {
                        let zero = func.dfg_mut().new_value().integer(0);
                        let minus = func
                            .dfg_mut()
                            .new_value()
                            .binary(BinaryOp::Sub, zero, target);
                        instrs.push(minus);
                        minus
                    }
                    UnaryOp::Not => {
                        let zero = func.dfg_mut().new_value().integer(0);
                        let not = func
                            .dfg_mut()
                            .new_value()
                            .binary(BinaryOp::Eq, zero, target);
                        instrs.push(not);
                        not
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

impl MulExp {
    pub fn dump(
        &self,
        func: &mut FunctionData,
        instrs: &mut Vec<Value>,
        decls: &HashMap<String, Symbol>,
    ) -> Value {
        match self {
            MulExp::UnaryExp(unary) => unary.dump(func, instrs, decls),
            MulExp::MulExp(left, op, right) => {
                let lhs = left.dump(func, instrs, decls);
                let rhs = right.dump(func, instrs, decls);
                let mul_value = match op {
                    MulOp::Mul => func.dfg_mut().new_value().binary(BinaryOp::Mul, lhs, rhs),
                    MulOp::Div => func.dfg_mut().new_value().binary(BinaryOp::Div, lhs, rhs),
                    MulOp::Mod => func.dfg_mut().new_value().binary(BinaryOp::Mod, lhs, rhs),
                };
                instrs.push(mul_value);
                mul_value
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

impl AddExp {
    pub fn dump(
        &self,
        func: &mut FunctionData,
        instrs: &mut Vec<Value>,
        decls: &HashMap<String, Symbol>,
    ) -> Value {
        match self {
            AddExp::MulExp(mul) => mul.dump(func, instrs, decls),
            AddExp::AddExp(left, op, right) => {
                let lhs = left.dump(func, instrs, decls);
                let rhs = right.dump(func, instrs, decls);
                let add_value = match op {
                    AddOp::Plus => func.dfg_mut().new_value().binary(BinaryOp::Add, lhs, rhs),
                    AddOp::Minus => func.dfg_mut().new_value().binary(BinaryOp::Sub, lhs, rhs),
                };
                instrs.push(add_value);
                add_value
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

impl RelExp {
    pub fn dump(
        &self,
        func: &mut FunctionData,
        instrs: &mut Vec<Value>,
        decls: &HashMap<String, Symbol>,
    ) -> Value {
        match self {
            RelExp::AddExp(add) => add.dump(func, instrs, decls),
            RelExp::RelExp(left, op, right) => {
                let lhs = left.dump(func, instrs, decls);
                let rhs = right.dump(func, instrs, decls);
                let rel_value = match op {
                    RelOp::Lt => func.dfg_mut().new_value().binary(BinaryOp::Lt, lhs, rhs),
                    RelOp::Gt => func.dfg_mut().new_value().binary(BinaryOp::Gt, lhs, rhs),
                    RelOp::Le => func.dfg_mut().new_value().binary(BinaryOp::Le, lhs, rhs),
                    RelOp::Ge => func.dfg_mut().new_value().binary(BinaryOp::Ge, lhs, rhs),
                };
                instrs.push(rel_value);
                rel_value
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

impl EqExp {
    pub fn dump(
        &self,
        func: &mut FunctionData,
        instrs: &mut Vec<Value>,
        decls: &HashMap<String, Symbol>,
    ) -> Value {
        match self {
            EqExp::RelExp(rel) => rel.dump(func, instrs, decls),
            EqExp::EqExp(left, op, right) => {
                let lhs = left.dump(func, instrs, decls);
                let rhs = right.dump(func, instrs, decls);
                let eq_value = match op {
                    EqOp::Eq => func.dfg_mut().new_value().binary(BinaryOp::Eq, lhs, rhs),
                    EqOp::Neq => func.dfg_mut().new_value().binary(BinaryOp::NotEq, lhs, rhs),
                };
                instrs.push(eq_value);
                eq_value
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

impl LAndExp {
    pub fn dump(
        &self,
        func: &mut FunctionData,
        instrs: &mut Vec<Value>,
        decls: &HashMap<String, Symbol>,
    ) -> Value {
        match self {
            LAndExp::EqExp(eq) => eq.dump(func, instrs, decls),
            LAndExp::LAndExp(left, right) => {
                let lhs = left.dump(func, instrs, decls);
                let rhs = right.dump(func, instrs, decls);

                let zero = func.dfg_mut().new_value().integer(0);
                let left = func
                    .dfg_mut()
                    .new_value()
                    .binary(BinaryOp::NotEq, lhs, zero);
                instrs.push(left);
                let right = func
                    .dfg_mut()
                    .new_value()
                    .binary(BinaryOp::NotEq, rhs, zero);
                instrs.push(right);

                let land_value = func
                    .dfg_mut()
                    .new_value()
                    .binary(BinaryOp::And, left, right);
                instrs.push(land_value);
                land_value
            }
        }
    }
}

#[derive(Debug)]
pub enum LOrExp {
    LAndExp(Box<LAndExp>),
    LOrExp(Box<LOrExp>, Box<LAndExp>),
}

impl LOrExp {
    pub fn dump(
        &self,
        func: &mut FunctionData,
        instrs: &mut Vec<Value>,
        decls: &HashMap<String, Symbol>,
    ) -> Value {
        match self {
            LOrExp::LAndExp(land) => land.dump(func, instrs, decls),
            LOrExp::LOrExp(left, right) => {
                let lhs = left.dump(func, instrs, decls);
                let rhs = right.dump(func, instrs, decls);
                let lor_value = func.dfg_mut().new_value().binary(BinaryOp::Or, lhs, rhs);
                instrs.push(lor_value);
                let zero = func.dfg_mut().new_value().integer(0);
                let result = func
                    .dfg_mut()
                    .new_value()
                    .binary(BinaryOp::NotEq, lor_value, zero);
                instrs.push(result);
                result
            }
        }
    }
}

#[derive(Debug)]
pub enum ConstExp {
    Exp(Exp),
}

pub trait ConstEval {
    fn eval(&self, decls: &HashMap<String, Symbol>) -> i32;
}

impl ConstEval for ConstExp {
    fn eval(&self, decls: &HashMap<String, Symbol>) -> i32 {
        match self {
            ConstExp::Exp(exp) => exp.eval(decls),
        }
    }
}

impl ConstEval for Exp {
    fn eval(&self, decls: &HashMap<String, Symbol>) -> i32 {
        match self {
            Exp::LOr(lor) => lor.eval(decls),
        }
    }
}

impl ConstEval for LOrExp {
    fn eval(&self, decls: &HashMap<String, Symbol>) -> i32 {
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
    fn eval(&self, decls: &HashMap<String, Symbol>) -> i32 {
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
    fn eval(&self, decls: &HashMap<String, Symbol>) -> i32 {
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
    fn eval(&self, decls: &HashMap<String, Symbol>) -> i32 {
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
    fn eval(&self, decls: &HashMap<String, Symbol>) -> i32 {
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
    fn eval(&self, decls: &HashMap<String, Symbol>) -> i32 {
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
    fn eval(&self, decls: &HashMap<String, Symbol>) -> i32 {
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
    fn eval(&self, decls: &HashMap<String, Symbol>) -> i32 {
        match self {
            PrimaryExp::Number(num) => *num,
            PrimaryExp::LVal(lval) => {
                // panic!("LVal cannot be evaluated as a constant");
                match lval {
                    LVal::Ident(name) => {
                        if decls.contains_key(name) {
                            match decls.get(name).unwrap() {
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
