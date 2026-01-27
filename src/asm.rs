use koopa::ir::entities::ValueData;
use koopa::ir::*;

pub trait GenerateAsm {
    fn generate(&self, asm: &mut String, fn_data: Option<&FunctionData>);
}

impl GenerateAsm for Program {
    fn generate(&self, asm: &mut String, _: Option<&FunctionData>) {
        asm.clear();
        asm.push_str("  .text\n");
        for &func in self.func_layout() {
            self.func(func).generate(asm, None);
        }
    }
}

impl GenerateAsm for FunctionData {
    fn generate(&self, asm: &mut String, _: Option<&FunctionData>) {
        let name = self.name().trim_start_matches('@').trim_start_matches('%');
        asm.push_str(&format!("  .global {}\n", name));
        asm.push_str(&format!("{}:\n", name));
        for (&bb, node) in self.layout().bbs() {
            for &inst in node.insts().keys() {
                self.dfg().value(inst).generate(asm, Some(self));
            }
        }
    }
}

impl GenerateAsm for ValueData {
    fn generate(&self, asm: &mut String, _fn_data: Option<&FunctionData>) {
        match _fn_data {
            Some(fn_data) => match self.kind() {
                ValueKind::Return(ret) => {
                    if let Some(value) = ret.value() {
                        fn_data.dfg().value(value).generate(asm, Some(fn_data));
                    }
                    asm.push_str("  ret \n");
                }
                ValueKind::Integer(i) => {
                    asm.push_str(&format!("  li a0, {}\n", i.value()));
                }
                _ => unreachable!(),
            },
            None => {}
        }
    }
}
