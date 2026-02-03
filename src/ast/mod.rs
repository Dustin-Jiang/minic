pub mod control;
pub mod ctx;
pub mod exp;
pub mod func;
pub mod stmt;
pub mod symbol;
pub mod variable;

use ctx::Ctx;
use koopa::ir::Program;

pub(in crate::ast) trait GenerateAst<'ctx> {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<koopa::ir::Value>;
}
