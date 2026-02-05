use koopa::ir::builder_traits::*;
use koopa::ir::*;

use super::GenerateAst;
use super::ctx::*;
use super::exp::Exp;
use super::stmt::*;
use super::symbol::*;
use super::variable::{Decl, VarType};

#[derive(Debug)]
pub struct CompUnit {
    pub global_defs: Vec<GlobalDef>,
}

impl CompUnit {
    pub fn dump(&self, program: &mut Program, ctx: &mut Ctx) {
        let mut new_decl = |name: &str, params_ty, ret_ty| {
            ctx.new_func(
                name.to_string(),
                program.new_func(FunctionData::new_decl(
                    format!("@{}", name),
                    params_ty,
                    ret_ty,
                )),
            )
        };
        // generate SysY library function declarations
        new_decl("getint", vec![], Type::get_i32());
        new_decl("getch", vec![], Type::get_i32());
        new_decl(
            "getarray",
            vec![Type::get_pointer(Type::get_i32())],
            Type::get_i32(),
        );
        new_decl("putint", vec![Type::get_i32()], Type::get_unit());
        new_decl("putch", vec![Type::get_i32()], Type::get_unit());
        new_decl(
            "putarray",
            vec![Type::get_i32(), Type::get_pointer(Type::get_i32())],
            Type::get_unit(),
        );
        new_decl("starttime", vec![], Type::get_unit());
        new_decl("stoptime", vec![], Type::get_unit());
        self.global_defs.iter().for_each(|def| {
            def.dump(program, ctx);
        });
    }
}

#[derive(Debug)]
pub enum GlobalDef {
    Decl(Decl),
    FuncDef(FuncDef),
}

impl<'ctx> GenerateAst<'ctx> for GlobalDef {
    fn dump(&'ctx self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        match self {
            GlobalDef::Decl(decl) => decl.dump(program, ctx),
            GlobalDef::FuncDef(func_def) => {
                func_def.dump(program, ctx);
                None
            }
        }
    }
}

#[derive(Debug)]
pub struct FuncDef {
    pub func_type: VarType,
    pub ident: String,
    pub params: Vec<FuncFParam>,
    pub block: Block,
}

impl FuncDef {
    fn dump(&self, program: &mut Program, ctx: &mut Ctx) {
        let params_ty = self
            .params
            .iter()
            .map(|param| param.get_type())
            .collect::<Vec<_>>();

        let func = program.new_func(FunctionData::new(
            format!("@{}", self.ident).into(),
            params_ty,
            self.func_type.dump(),
        ));
        let func_data = program.func_mut(func);
        ctx.new_func(self.ident.clone(), func);

        let entry_bb = func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%entry".into()));
        let ret_bb = func_data
            .dfg_mut()
            .new_bb()
            .basic_block(Some("%end".into()));

        func_data.layout_mut().bbs_mut().extend([entry_bb]);

        let zero = func_data.dfg_mut().new_value().integer(0);
        let ret_var = func_data.dfg_mut().new_value().alloc(Type::get_i32());
        let store = func_data.dfg_mut().new_value().store(zero, ret_var);
        func_data
            .layout_mut()
            .bb_mut(entry_bb)
            .insts_mut()
            .extend([ret_var, store]);

        let func_ctx = FuncCtx::new(entry_bb, func, ret_var, ret_bb);

        let prev_func_ctx = ctx.push_func(func_ctx);
        ctx.push_scope();
        {
            self.params.iter().enumerate().for_each(|(idx, param)| {
                let var = func_data.dfg_mut().new_value().alloc(param.get_type());
                ctx.new_var(param.ident.clone(), Symbol::Var(var));
                let val = func_data.params()[idx];
                let store = func_data.dfg_mut().new_value().store(val, var);
                func_data
                    .layout_mut()
                    .bb_mut(entry_bb)
                    .insts_mut()
                    .extend([var, store]);
            });
            self.block.dump(program, ctx);
        }
        ctx.pop_scope();
        ctx.pop_func(prev_func_ctx);

        let func_data = program.func_mut(func);

        func_data.layout_mut().bbs_mut().extend([ret_bb]);

        let ret_val = func_data.dfg_mut().new_value().load(ret_var);
        let ret = func_data.dfg_mut().new_value().ret(Some(ret_val));
        func_data
            .layout_mut()
            .bb_mut(ret_bb)
            .insts_mut()
            .extend([ret_val, ret]);
    }
}

#[derive(Debug)]
pub struct FuncFParam {
    pub btype: VarType,
    pub ident: String,
}

impl FuncFParam {
    pub fn get_type(&self) -> Type {
        self.btype.dump()
    }
}

#[derive(Debug)]
pub struct FuncCall {
    pub ident: String,
    pub args: Vec<Exp>,
}

impl<'ctx> GenerateAst<'ctx> for FuncCall {
    fn dump(&self, program: &mut Program, ctx: &'ctx mut Ctx) -> Option<Value> {
        let arg_values = self
            .args
            .iter()
            .map(|arg| arg.dump(program, ctx).unwrap())
            .collect::<Vec<_>>();

        let callee = ctx
            .funcs()
            .get(&self.ident)
            .copied()
            .expect(format!("Function {} is not exist. ", self.ident).as_str());
        let call = ctx.func_ctx().new_value(program).call(callee, arg_values);
        ctx.func_ctx().push_instrs(program, [call]);
        Some(call)
    }
}
