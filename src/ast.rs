use koopa::ir::builder_traits::*;
use koopa::ir::*;

#[derive(Debug)]
pub struct CompUnit {
    pub func_def: FuncDef,
}

impl CompUnit {
    pub fn dump(&self) -> Program {
        let mut program = Program::new();
        self.func_def.dump(&mut program);
        program
    }
}

#[derive(Debug)]
pub struct FuncDef {
    pub func_type: FuncType,
    pub ident: String,
    pub block: Block,
}

impl FuncDef {
    fn dump(&self, program: &mut Program) {
        let func = program.new_func(FunctionData::new(
            format!("@{}", self.ident).into(),
            vec![],
            self.func_type.dump(),
        ));
        let func_data = program.func_mut(func);
        self.block.dump(func_data);
    }
}

#[derive(Debug)]
pub enum FuncType {
    Int,
}

impl FuncType {
    pub fn dump(&self) -> Type {
        match self {
            FuncType::Int => Type::get_i32(),
        }
    }
}

#[derive(Debug)]
pub struct Block {
    pub stmt: Stmt,
}

impl Block {
    pub fn dump(&self, func: &mut FunctionData) {
        let block = func.dfg_mut().new_bb().basic_block(Some("%entry".into()));
        func.layout_mut().bbs_mut().extend([block]);
        self.stmt.dump(func, block);
    }
}

#[derive(Debug)]
pub struct Stmt {
    pub exp: Exp,
}

impl Stmt {
    pub fn dump(&self, func: &mut FunctionData, bb: BasicBlock) {
        let mut instrs: Vec<Value> = vec![];
        let res = self.exp.dump(func, &mut instrs);
        let ret = func.dfg_mut().new_value().ret(Some(res));
        instrs.push(ret);
        func.layout_mut().bb_mut(bb).insts_mut().extend(instrs);
    }
}

#[derive(Debug)]
pub enum Exp {
    LOr(LOrExp),
}

impl Exp {
    pub fn dump(&self, func: &mut FunctionData, instrs: &mut Vec<Value>) -> Value {
        match self {
            Exp::LOr(lor) => lor.dump(func, instrs),
        }
    }
}

#[derive(Debug)]
pub enum PrimaryExp {
    Number(i32),
    Exp(Exp),
}

impl PrimaryExp {
    pub fn dump(&self, func: &mut FunctionData, instrs: &mut Vec<Value>) -> Value {
        match self {
            PrimaryExp::Number(num) => {
                let val = func.dfg_mut().new_value().integer(*num);
                return val;
            }
            PrimaryExp::Exp(exp) => exp.dump(func, instrs),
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
    pub fn dump(&self, func: &mut FunctionData, instrs: &mut Vec<Value>) -> Value {
        match self {
            UnaryExp::Primary(primary) => primary.dump(func, instrs),
            UnaryExp::Unary(op, exp) => {
                let target = exp.dump(func, instrs);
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
    pub fn dump(&self, func: &mut FunctionData, instrs: &mut Vec<Value>) -> Value {
        match self {
            MulExp::UnaryExp(unary) => unary.dump(func, instrs),
            MulExp::MulExp(left, op, right) => {
                let lhs = left.dump(func, instrs);
                let rhs = right.dump(func, instrs);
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
    pub fn dump(&self, func: &mut FunctionData, instrs: &mut Vec<Value>) -> Value {
        match self {
            AddExp::MulExp(mul) => mul.dump(func, instrs),
            AddExp::AddExp(left, op, right) => {
                let lhs = left.dump(func, instrs);
                let rhs = right.dump(func, instrs);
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
    pub fn dump(&self, func: &mut FunctionData, instrs: &mut Vec<Value>) -> Value {
        match self {
            RelExp::AddExp(add) => add.dump(func, instrs),
            RelExp::RelExp(left, op, right) => {
                let lhs = left.dump(func, instrs);
                let rhs = right.dump(func, instrs);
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
    pub fn dump(&self, func: &mut FunctionData, instrs: &mut Vec<Value>) -> Value {
        match self {
            EqExp::RelExp(rel) => rel.dump(func, instrs),
            EqExp::EqExp(left, op, right) => {
                let lhs = left.dump(func, instrs);
                let rhs = right.dump(func, instrs);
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
    pub fn dump(&self, func: &mut FunctionData, instrs: &mut Vec<Value>) -> Value {
        match self {
            LAndExp::EqExp(eq) => eq.dump(func, instrs),
            LAndExp::LAndExp(left, right) => {
                let lhs = left.dump(func, instrs);
                let rhs = right.dump(func, instrs);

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
    pub fn dump(&self, func: &mut FunctionData, instrs: &mut Vec<Value>) -> Value {
        match self {
            LOrExp::LAndExp(land) => land.dump(func, instrs),
            LOrExp::LOrExp(left, right) => {
                let lhs = left.dump(func, instrs);
                let rhs = right.dump(func, instrs);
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
