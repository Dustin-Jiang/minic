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
    Unary(UnaryExp),
}

impl Exp {
    pub fn dump(&self, func: &mut FunctionData, instrs: &mut Vec<Value>) -> Value {
        match self {
            Exp::Unary(unary) => unary.dump(func, instrs),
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
