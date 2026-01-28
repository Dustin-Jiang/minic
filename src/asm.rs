use koopa::ir::entities::ValueData;
use koopa::ir::*;

pub trait GenerateAsm {
    fn generate(&self, asm: &mut String, fn_data: Option<&FunctionData>, reg: &mut i32) -> String;
}

impl GenerateAsm for Program {
    fn generate(&self, asm: &mut String, _: Option<&FunctionData>, _: &mut i32) -> String {
        asm.clear();
        asm.push_str("  .text\n");
        for &func in self.func_layout() {
            self.func(func).generate(asm, None, &mut 0);
        }
        return "".to_string();
    }
}

impl GenerateAsm for FunctionData {
    fn generate(&self, asm: &mut String, _: Option<&FunctionData>, _: &mut i32) -> String {
        let name = self.name().trim_start_matches('@').trim_start_matches('%');
        asm.push_str(&format!("  .global {}\n", name));
        asm.push_str(&format!("{}:\n", name));
        for (_, node) in self.layout().bbs() {
            for &inst in node.insts().keys() {
                let data = self.dfg().value(inst);
                if data.used_by().is_empty() {
                    data.generate(asm, Some(self), &mut 0);
                }
            }
        }
        return "".to_string();
    }
}

impl GenerateAsm for ValueData {
    fn generate(&self, asm: &mut String, _fn_data: Option<&FunctionData>, reg: &mut i32) -> String {
        match _fn_data {
            Some(fn_data) => match self.kind() {
                ValueKind::Return(ret) => {
                    if let Some(value) = ret.value() {
                        let location = fn_data.dfg().value(value).generate(asm, Some(fn_data), reg);
                        asm.push_str(&format!("  mv a0, {}\n", location));
                    }
                    asm.push_str("  ret \n");
                    return "".to_string();
                }
                ValueKind::Integer(i) => {
                    if i.value() == 0 {
                        return "x0".to_string();
                    }
                    let location = format!("t{}", *reg);
                    asm.push_str(&format!("  li {}, {}\n", location, i.value()));
                    *reg = (*reg + 1) % 7;
                    return location;
                }
                ValueKind::Binary(exp) => exp.generate(asm, Some(fn_data), reg),
                _ => unreachable!(),
            },
            None => unreachable!(),
        }
    }
}

impl GenerateAsm for koopa::ir::values::Binary {
    fn generate(&self, asm: &mut String, _fn_data: Option<&FunctionData>, reg: &mut i32) -> String {
        match _fn_data {
            Some(fn_data) => {
                let lhs = fn_data.dfg().value(self.lhs());
                let rhs = fn_data.dfg().value(self.rhs());

                let lhsr = lhs.generate(asm, Some(fn_data), reg);
                let rhsr = rhs.generate(asm, Some(fn_data), reg);

                let location = format!("t{}", *reg);
                match self.op() {
                    BinaryOp::Add => {
                        asm.push_str(&format!("  add {}, {}, {}\n", location, lhsr, rhsr));
                        *reg = (*reg + 1) % 7;
                    }
                    BinaryOp::Sub => {
                        asm.push_str(&format!("  sub {}, {}, {}\n", location, lhsr, rhsr));
                        *reg = (*reg + 1) % 7;
                    }
                    BinaryOp::Mul => {
                        asm.push_str(&format!("  mul {}, {}, {}\n", location, lhsr, rhsr));
                        *reg = (*reg + 1) % 7;
                    }
                    BinaryOp::Div => {
                        asm.push_str(&format!("  div {}, {}, {}\n", location, lhsr, rhsr));
                        *reg = (*reg + 1) % 7;
                    }
                    BinaryOp::Mod => {
                        asm.push_str(&format!("  rem {}, {}, {}\n", location, lhsr, rhsr));
                        *reg = (*reg + 1) % 7;
                    }
                    BinaryOp::Eq => {
                        asm.push_str(&format!("  xor {}, {}, {}\n", location, lhsr, rhsr));
                        asm.push_str(&format!("  seqz {}, {}\n", location, location));
                        *reg = (*reg + 1) % 7;
                    }
                    BinaryOp::NotEq => {
                        asm.push_str(&format!("  xor {}, {}, {}\n", location, lhsr, rhsr));
                        asm.push_str(&format!("  snez {}, {}\n", location, location));
                        *reg = (*reg + 1) % 7;
                    }
                    BinaryOp::Ge => {
                        asm.push_str(&format!("  slt {}, {}, {}\n", location, lhsr, rhsr));
                        asm.push_str(&format!("  xori {}, {}, 1\n", location, location));
                        *reg = (*reg + 1) % 7;
                    }
                    BinaryOp::Gt => {
                        asm.push_str(&format!("  sgt {}, {}, {}\n", location, lhsr, rhsr));
                        *reg = (*reg + 1) % 7;
                    }
                    BinaryOp::Le => {
                        asm.push_str(&format!("  slt {}, {}, {}\n", location, rhsr, lhsr));
                        asm.push_str(&format!("  xori {}, {}, 1\n", location, location));
                        *reg = (*reg + 1) % 7;
                    }
                    BinaryOp::Lt => {
                        asm.push_str(&format!("  slt {}, {}, {}\n", location, lhsr, rhsr));
                        *reg = (*reg + 1) % 7;
                    }
                    BinaryOp::And => {
                        asm.push_str(&format!("  and {}, {}, {}\n", location, lhsr, rhsr));
                        *reg = (*reg + 1) % 7;
                    }
                    BinaryOp::Or => {
                        asm.push_str(&format!("  or {}, {}, {}\n", location, lhsr, rhsr));
                        *reg = (*reg + 1) % 7;
                    }
                    _ => unreachable!(),
                }

                return location;
            }
            None => unreachable!(),
        }
    }
}
