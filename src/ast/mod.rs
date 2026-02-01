pub mod control;
pub mod ctx;
pub mod exp;
pub mod func;
pub mod stmt;
pub mod symbol;
pub mod variable;

use ctx::Ctx;

pub(in crate::ast) trait GenerateAst {
    fn dump(&self, ctx: &mut Ctx) -> Option<koopa::ir::Value>;
}
