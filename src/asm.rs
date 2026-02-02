use koopa::ir::entities::ValueData;
use koopa::ir::*;

type Symbols = std::collections::HashMap<Value, i32>;
type BasicBlockLabels = std::collections::HashMap<BasicBlock, String>;

pub struct AsmContext<'a> {
    pub symbols: Option<&'a mut Symbols>,
    pub id: Option<Value>,
    pub bb_labels: BasicBlockLabels,
}

pub trait GenerateAsm {
    fn generate(&self, asm: &mut String, fn_data: Option<&FunctionData>, ctx: &mut AsmContext);
}

impl GenerateAsm for Program {
    fn generate(&self, asm: &mut String, _: Option<&FunctionData>, _: &mut AsmContext) {
        asm.clear();
        asm.push_str("  .text\n");

        let symbols = &mut Symbols::new();

        let mut ctx = AsmContext {
            symbols: Some(symbols),
            id: None,
            bb_labels: BasicBlockLabels::new(),
        };

        for &func in self.func_layout() {
            self.func(func).generate(asm, None, &mut ctx);
        }
    }
}

impl GenerateAsm for FunctionData {
    fn generate(&self, asm: &mut String, _: Option<&FunctionData>, ctx: &mut AsmContext) {
        let name = self.name().trim_start_matches('@').trim_start_matches('%');
        asm.push_str(&format!("  .global {}\n", name));
        asm.push_str(&format!("{}:\n", name));

        let mut id = 0;
        for (bb, _) in self.layout().bbs() {
            let bb_data = self.dfg().bb(*bb);
            let label = match bb_data
                .name()
                .as_ref()
                .unwrap()
                .trim_start_matches(['@', '%'])
            {
                "entry" => "entry".to_string(),
                "end" => "end".to_string(),
                label => {
                    let label_fmt = format!(".L{}_{}", label, id);
                    id += 1;
                    label_fmt
                }
            };
            ctx.bb_labels.insert(*bb, label);
        }

        let mut inner = String::new();
        for (bb, node) in self.layout().bbs() {
            match ctx.bb_labels.get(bb).unwrap().as_str() {
                "entry" => {}
                "end" => {
                    continue;
                }
                label => {
                    inner.push_str(&format!("{}:\n", label));
                }
            }

            for &inst in node.insts().keys() {
                let data = self.dfg().value(inst);
                if data.used_by().is_empty() {
                    ctx.id = Some(inst);
                    data.generate(&mut inner, Some(self), ctx);
                }
            }
        }

        for (bb, node) in self.layout().bbs() {
            if ctx.bb_labels.get(bb).unwrap().as_str() == "end" {
                inner.push_str("end:\n");
                for &inst in node.insts().keys() {
                    let data = self.dfg().value(inst);
                    if data.used_by().is_empty() {
                        ctx.id = Some(inst);
                        data.generate(&mut inner, Some(self), ctx);
                    }
                }
            }
        }

        let symbols = ctx.symbols.as_mut().unwrap();
        let stack_cnt = symbols.len();
        let stack_size = (stack_cnt * 4 + 15) / 16 * 16; // align to 16 bytes

        // function prologue
        asm.push_str(&format!("  addi sp, sp, -{}\n", stack_size));
        asm.push_str(&inner);
        // function epilogue
        asm.push_str(&format!("  addi sp, sp, {}\n", stack_size));
        asm.push_str("  ret \n");
    }
}

impl GenerateAsm for ValueData {
    fn generate(&self, asm: &mut String, _fn_data: Option<&FunctionData>, ctx: &mut AsmContext) {
        match _fn_data {
            Some(fn_data) => match self.kind() {
                ValueKind::Return(ret) => {
                    // set return value
                    if let Some(value) = ret.value() {
                        ctx.id = Some(value);
                        fn_data.dfg().value(value).generate(asm, Some(fn_data), ctx);

                        if let Some(symbols) = &mut ctx.symbols
                            && let Some(offset) = symbols.get(&value)
                        {
                            asm.push_str(&format!("  lw a0, {}(sp)\n", offset));
                        } else {
                            asm.push_str("  mv a0, t0\n");
                        }
                    }
                    // return
                    // asm.push_str("  ret \n");
                }
                ValueKind::Integer(i) => {
                    i.reg(asm, "t0".to_string());
                }
                ValueKind::Binary(exp) => exp.generate(asm, Some(fn_data), ctx),
                ValueKind::Alloc(alloc) => alloc.generate(asm, Some(fn_data), ctx),
                ValueKind::Store(store) => store.generate(asm, Some(fn_data), ctx),
                ValueKind::Load(load) => load.generate(asm, Some(fn_data), ctx),
                ValueKind::Branch(branch) => branch.generate(asm, Some(fn_data), ctx),
                ValueKind::Jump(jump) => jump.generate(asm, Some(fn_data), ctx),
                _ => unreachable!(),
            },
            None => unreachable!(),
        }
    }
}

impl GenerateAsm for koopa::ir::values::Binary {
    fn generate(&self, asm: &mut String, _fn_data: Option<&FunctionData>, ctx: &mut AsmContext) {
        match _fn_data {
            Some(fn_data) => {
                let lhs = fn_data.dfg().value(self.lhs());
                let rhs = fn_data.dfg().value(self.rhs());
                let id = ctx.id.unwrap();

                ctx.id = Some(self.lhs());
                lhs.generate(asm, Some(fn_data), ctx);
                ctx.id = Some(self.rhs());
                rhs.generate(asm, Some(fn_data), ctx);

                let symbols = ctx.symbols.as_mut().unwrap();

                let lhsr = {
                    if let Some(offset) = symbols.get(&self.lhs()) {
                        asm.push_str(&format!("  lw t0, {}(sp)\n", offset));
                        "t0".to_string()
                    } else {
                        match lhs.kind() {
                            ValueKind::Integer(i) => i.reg(asm, "t0".to_string()),
                            _ => unreachable!(),
                        }
                    }
                };
                let rhsr = {
                    if let Some(offset) = symbols.get(&self.rhs()) {
                        asm.push_str(&format!("  lw t1, {}(sp)\n", offset));
                        "t1".to_string()
                    } else {
                        match rhs.kind() {
                            ValueKind::Integer(i) => i.reg(asm, "t1".to_string()),
                            _ => unreachable!(),
                        }
                    }
                };
                let location = "t2".to_string();

                match self.op() {
                    BinaryOp::Add => {
                        asm.push_str(&format!("  add {}, {}, {}\n", location, lhsr, rhsr));
                    }
                    BinaryOp::Sub => {
                        asm.push_str(&format!("  sub {}, {}, {}\n", location, lhsr, rhsr));
                    }
                    BinaryOp::Mul => {
                        asm.push_str(&format!("  mul {}, {}, {}\n", location, lhsr, rhsr));
                    }
                    BinaryOp::Div => {
                        asm.push_str(&format!("  div {}, {}, {}\n", location, lhsr, rhsr));
                    }
                    BinaryOp::Mod => {
                        asm.push_str(&format!("  rem {}, {}, {}\n", location, lhsr, rhsr));
                    }
                    BinaryOp::Eq => {
                        asm.push_str(&format!("  xor {}, {}, {}\n", location, lhsr, rhsr));
                        asm.push_str(&format!("  seqz {}, {}\n", location, location));
                    }
                    BinaryOp::NotEq => {
                        asm.push_str(&format!("  xor {}, {}, {}\n", location, lhsr, rhsr));
                        asm.push_str(&format!("  snez {}, {}\n", location, location));
                    }
                    BinaryOp::Ge => {
                        asm.push_str(&format!("  slt {}, {}, {}\n", location, lhsr, rhsr));
                        asm.push_str(&format!("  xori {}, {}, 1\n", location, location));
                    }
                    BinaryOp::Gt => {
                        asm.push_str(&format!("  sgt {}, {}, {}\n", location, lhsr, rhsr));
                    }
                    BinaryOp::Le => {
                        asm.push_str(&format!("  slt {}, {}, {}\n", location, rhsr, lhsr));
                        asm.push_str(&format!("  xori {}, {}, 1\n", location, location));
                    }
                    BinaryOp::Lt => {
                        asm.push_str(&format!("  slt {}, {}, {}\n", location, lhsr, rhsr));
                    }
                    BinaryOp::And => {
                        asm.push_str(&format!("  and {}, {}, {}\n", location, lhsr, rhsr));
                    }
                    BinaryOp::Or => {
                        asm.push_str(&format!("  or {}, {}, {}\n", location, lhsr, rhsr));
                    }
                    _ => unreachable!(),
                }

                let offset = symbols.len() * 4;
                asm.push_str(&format!("  sw {}, {}(sp)\n", location, symbols.len() * 4));
                symbols.insert(id, offset as i32);
            }
            None => unreachable!(),
        }
    }
}

impl GenerateAsm for koopa::ir::values::Alloc {
    fn generate(&self, _: &mut String, _fn_data: Option<&FunctionData>, ctx: &mut AsmContext) {
        let symbols = ctx.symbols.as_mut().unwrap();
        let id = ctx.id.unwrap();
        if symbols.contains_key(&id) {
            return;
        }
        let offset = symbols.len() * 4;
        symbols.insert(id, offset as i32);
    }
}

impl GenerateAsm for koopa::ir::values::Store {
    fn generate(&self, asm: &mut String, _fn_data: Option<&FunctionData>, ctx: &mut AsmContext) {
        match _fn_data {
            Some(fn_data) => {
                ctx.id = Some(self.value());
                fn_data
                    .dfg()
                    .value(self.value())
                    .generate(asm, Some(fn_data), ctx);

                ctx.id = Some(self.dest());
                fn_data
                    .dfg()
                    .value(self.dest())
                    .generate(asm, Some(fn_data), ctx);

                let symbols = ctx.symbols.as_mut().unwrap();
                if let Some(offset) = symbols.get(&self.value()) {
                    asm.push_str(&format!("  lw t0, {}(sp)\n", offset));
                }
                if let Some(location) = symbols.get(&self.dest()) {
                    asm.push_str(&format!("  sw t0, {}(sp)\n", location));
                } else {
                    unreachable!("Trying to store to unallocated address");
                }
            }
            None => unreachable!(),
        }
    }
}

impl GenerateAsm for koopa::ir::values::Load {
    fn generate(&self, asm: &mut String, _fn_data: Option<&FunctionData>, ctx: &mut AsmContext) {
        match _fn_data {
            Some(fn_data) => {
                let id = ctx.id.unwrap();

                ctx.id = Some(self.src());
                fn_data
                    .dfg()
                    .value(self.src())
                    .generate(asm, Some(fn_data), ctx);

                let symbols = ctx.symbols.as_mut().unwrap();
                if let Some(location) = symbols.get(&self.src()) {
                    asm.push_str(&format!("  lw t0, {}(sp)\n", location));
                    let offset = symbols.len() * 4;
                    asm.push_str(&format!("  sw t0, {}(sp)\n", offset));
                    symbols.insert(id, offset as i32);
                }
            }
            None => unreachable!(),
        }
    }
}

impl GenerateAsm for koopa::ir::values::Branch {
    fn generate(&self, asm: &mut String, _fn_data: Option<&FunctionData>, ctx: &mut AsmContext) {
        match _fn_data {
            Some(fn_data) => {
                ctx.id = Some(self.cond());
                fn_data
                    .dfg()
                    .value(self.cond())
                    .generate(asm, Some(fn_data), ctx);

                let symbols = ctx.symbols.as_mut().unwrap();

                if let Some(offset) = symbols.get(&self.cond()) {
                    asm.push_str(&format!("  lw t0, {}(sp)\n", offset));
                } else {
                    match fn_data.dfg().value(self.cond()).kind() {
                        ValueKind::Integer(i) => {
                            i.reg(asm, "t0".to_string());
                        }
                        _ => unreachable!(),
                    }
                }

                let then_label = ctx.bb_labels.get(&self.true_bb()).unwrap();
                let else_label = ctx.bb_labels.get(&self.false_bb()).unwrap();

                asm.push_str(&format!("  bnez t0, {}\n", then_label));
                asm.push_str(&format!("  j {}\n", else_label));
            }
            None => unreachable!(),
        }
    }
}

impl GenerateAsm for koopa::ir::values::Jump {
    fn generate(&self, asm: &mut String, _fn_data: Option<&FunctionData>, ctx: &mut AsmContext) {
        let target_label = ctx.bb_labels.get(&self.target()).unwrap();
        asm.push_str(&format!("  j {}\n", target_label));
    }
}

trait GenerateReg {
    fn reg(&self, asm: &mut String, location: String) -> String;
}

impl GenerateReg for koopa::ir::values::Integer {
    fn reg(&self, asm: &mut String, location: String) -> String {
        asm.push_str(&format!("  li {}, {}\n", location, self.value()));
        location
    }
}
