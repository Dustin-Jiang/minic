use koopa::ir::entities::ValueData;
use koopa::ir::*;

type Symbols = std::collections::HashMap<Value, i32>;
type Globals = std::collections::HashMap<Value, String>;
type BasicBlockLabels = std::collections::HashMap<BasicBlock, String>;

pub struct AsmContext<'a> {
    pub symbols: Symbols,
    pub spilled_cnt: usize,
    pub id: Option<Value>,
    pub bb_labels: BasicBlockLabels,
    pub program: Option<&'a Program>,
    pub globals: Option<&'a Globals>,
}

impl<'a> AsmContext<'a> {
    pub fn new() -> Self {
        AsmContext {
            symbols: Symbols::new(),
            spilled_cnt: 0,
            id: None,
            bb_labels: BasicBlockLabels::new(),
            program: None,
            globals: None,
        }
    }
    pub fn alloc_stack(&mut self, id: Value) -> i32 {
        let offset = self.spilled_cnt * 4 + self.symbols.len() * 4;
        self.symbols.insert(id, offset as i32);
        offset as i32
    }
}

const REG_ARG_CNT: usize = 8;

pub trait GenerateAsm {
    fn generate(&self, asm: &mut String, fn_data: Option<&FunctionData>, ctx: &mut AsmContext);
}

impl<'a> GenerateAsm for Program {
    fn generate(&self, asm: &mut String, _: Option<&FunctionData>, _: &mut AsmContext) {
        asm.clear();
        let globals = self
            .inst_layout()
            .iter()
            .filter(|&inst| {
                let val = self.borrow_value(*inst);
                !val.used_by().is_empty()
            })
            .map(|&inst| {
                let val = self.borrow_value(inst);
                println!("Global var: {:#?}", val);
                let mut ctx = AsmContext::new();
                ctx.id = Some(inst);
                ctx.program = Some(self);
                val.generate(asm, None, &mut ctx);
                (inst, val.name().clone().unwrap())
            })
            .collect();

        for &func in self.func_layout() {
            let mut ctx = AsmContext::new();
            ctx.program = Some(self);
            ctx.globals = Some(&globals);
            self.func(func).generate(asm, None, &mut ctx);
        }
    }
}

impl GenerateAsm for FunctionData {
    fn generate(&self, asm: &mut String, _: Option<&FunctionData>, ctx: &mut AsmContext) {
        // skip declares
        if self.layout().entry_bb().is_none() {
            return;
        }

        let name = self.name().trim_start_matches('@').trim_start_matches('%');
        asm.push_str("\n  .text\n");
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
                label => {
                    let label_fmt = format!(".L{}_{}_{}", name, label, id);
                    id += 1;
                    label_fmt
                }
            };
            ctx.bb_labels.insert(*bb, label);
        }

        // Calculate spilled args
        for (_, value) in self.dfg().values() {
            if let ValueKind::Call(call) = value.kind() {
                let spilled = call.args().len().saturating_sub(REG_ARG_CNT);
                ctx.spilled_cnt = std::cmp::max(ctx.spilled_cnt, spilled);
            }
        }

        println!("[{}] spilled cnt: {}", self.name(), ctx.spilled_cnt);

        // Allocate stack space for local variables
        for (id, value) in self.dfg().values() {
            if value.kind().is_local_inst() {
                match value.kind() {
                    ValueKind::Integer(_) => {}
                    ValueKind::Call(call) => {
                        ctx.alloc_stack(*id);
                        call.args().iter().for_each(|arg| {
                            ctx.alloc_stack(*arg);
                        });
                    }
                    _ => {
                        if !value.used_by().is_empty() {
                            ctx.alloc_stack(*id);
                        }
                    }
                }
            }
        }

        // Allocate stack space for function parameters
        for (_, id) in self.params().iter().enumerate() {
            ctx.alloc_stack(*id);
        }

        // Calculate total stack size
        // stack_cnt = spilled_cnt + local_vars_cnt + 1 (for ra)
        let stack_cnt = ctx.spilled_cnt + ctx.symbols.len() + 1;
        let stack_size = (stack_cnt * 4 + 15) / 16 * 16; // align to 16 bytes

        // function prologue
        asm.push_str(&format!("  addi sp, sp, -{}\n", stack_size));
        asm.push_str(&format!("  sw ra, {}(sp)\n", stack_size - 4));

        // load arguments
        asm.push_str(&format!("  addi s0, sp, {}\n", stack_size));
        self.params().iter().for_each(|id| {
            if let ValueKind::FuncArgRef(arg) = self.dfg().value(*id).kind() {
                ctx.id = Some(*id);
                arg.generate(asm, Some(self), ctx);
            }
        });

        for (bb, node) in self.layout().bbs() {
            match ctx.bb_labels.get(bb).unwrap().as_str() {
                "entry" => {}
                label => {
                    asm.push_str(&format!("{}:\n", label));
                }
            }

            for &inst in node.insts().keys() {
                let data = self.dfg().value(inst);
                if data.used_by().is_empty() {
                    ctx.id = Some(inst);
                    data.generate(asm, Some(self), ctx);
                }
            }
        }

        // function body
        // function epilogue
        asm.push_str(&format!("  lw ra, {}(sp)\n", stack_size - 4));
        asm.push_str(&format!("  addi sp, sp, {}\n", stack_size));
        asm.push_str("  ret \n");
    }
}

impl GenerateAsm for ValueData {
    fn generate(&self, asm: &mut String, fn_data: Option<&FunctionData>, ctx: &mut AsmContext) {
        match self.kind() {
            ValueKind::Return(ret) => {
                // set return value
                if let Some(value) = ret.value()
                    && let Some(fn_data) = fn_data
                {
                    ctx.id = Some(value);
                    fn_data.dfg().value(value).generate(asm, Some(fn_data), ctx);

                    if let Some(offset) = ctx.symbols.get(&value) {
                        asm.push_str(&format!("  lw a0, {}(sp)\n", offset));
                    } else {
                        asm.push_str("  mv a0, t0\n");
                    }
                }
            }
            ValueKind::Integer(i) => {
                i.reg(asm, "t0".to_string());
            }
            ValueKind::Binary(exp) => exp.generate(asm, fn_data, ctx),
            ValueKind::Alloc(alloc) => alloc.generate(asm, fn_data, ctx),
            ValueKind::Store(store) => store.generate(asm, fn_data, ctx),
            ValueKind::Load(load) => load.generate(asm, fn_data, ctx),
            ValueKind::Branch(branch) => branch.generate(asm, fn_data, ctx),
            ValueKind::Jump(jump) => jump.generate(asm, fn_data, ctx),
            ValueKind::Call(call) => call.generate(asm, fn_data, ctx),
            ValueKind::FuncArgRef(_) => {}
            ValueKind::GlobalAlloc(alloc) => alloc.generate(asm, fn_data, ctx),
            _ => unreachable!(),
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

                let symbols = &mut ctx.symbols;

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

                let offset = symbols.get(&id).unwrap();
                asm.push_str(&format!("  sw {}, {}(sp)\n", location, offset));
                asm.push_str(&format!("  mv t0, {}\n", location));
            }
            None => unreachable!(),
        }
    }
}

impl GenerateAsm for koopa::ir::values::Alloc {
    fn generate(&self, _: &mut String, _fn_data: Option<&FunctionData>, ctx: &mut AsmContext) {
        let id = ctx.id.unwrap();
        if !ctx.symbols.contains_key(&id) {
            panic!("Allocating not reserved id");
        }
    }
}

impl GenerateAsm for koopa::ir::values::Store {
    fn generate(&self, asm: &mut String, _fn_data: Option<&FunctionData>, ctx: &mut AsmContext) {
        match _fn_data {
            Some(fn_data) => {
                ctx.id = Some(self.value());

                if let Some(value_data) = fn_data.dfg().values().get(&self.value()) {
                    value_data.generate(asm, Some(fn_data), ctx);
                }

                if let Some(offset) = ctx.symbols.get(&self.value()) {
                    asm.push_str(&format!("  lw t0, {}(sp)\n", offset));
                }

                if let Some(location) = ctx.symbols.get(&self.dest()) {
                    asm.push_str(&format!("  sw t0, {}(sp)\n", location));
                } else if let Some(name) = ctx.globals.unwrap().get(&self.dest()) {
                    let name = name.trim_start_matches(['@', '%']);
                    asm.push_str(&format!("  la t1, {}\n", name));
                    asm.push_str(&format!("  sw t0, 0(t1)\n"));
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
        let fn_data = _fn_data.expect("fn_data is not exist");
        let id = ctx.id.unwrap();

        ctx.id = Some(self.src());
        if let Some(value_data) = fn_data.dfg().values().get(&self.src()) {
            value_data.generate(asm, Some(fn_data), ctx);
            if let Some(location) = ctx.symbols.get(&self.src())
                && let Some(target) = ctx.symbols.get(&id)
            {
                asm.push_str(&format!("  lw t0, {}(sp)\n", location));
                asm.push_str(&format!("  sw t0, {}(sp)\n", target));
            }
        } else {
            if let Some(name) = ctx.globals.unwrap().get(&self.src())
                && let Some(target) = ctx.symbols.get(&id)
            {
                let name = name.trim_start_matches(['@', '%']);
                asm.push_str(&format!("  la t1, {}\n", name));
                asm.push_str(&format!("  lw t0, 0(t1)\n"));
                asm.push_str(&format!("  sw t0, {}(sp)\n", target));
            } else {
                unreachable!("Trying to load from unallocated address");
            }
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

                if let Some(offset) = ctx.symbols.get(&self.cond()) {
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

impl GenerateAsm for koopa::ir::values::Call {
    fn generate(&self, asm: &mut String, _fn_data: Option<&FunctionData>, ctx: &mut AsmContext) {
        let id = ctx.id.unwrap();
        let fn_data = _fn_data.unwrap();
        let spilled = self.args().len().saturating_sub(REG_ARG_CNT);
        ctx.spilled_cnt = std::cmp::max(ctx.spilled_cnt, spilled);

        self.args().iter().for_each(|value| {
            ctx.id = Some(*value);
            fn_data
                .dfg()
                .value(*value)
                .generate(asm, Some(fn_data), ctx);
            asm.push_str(&format!(
                "  sw t0, {}(sp)\n",
                ctx.symbols.get(value).unwrap()
            ));
        });

        self.args().iter().enumerate().for_each(|(idx, value)| {
            let src = ctx.symbols.get(value).unwrap();
            asm.push_str(&format!("  lw t0, {}(sp)\n", src));
            let instr = match idx {
                n if n < REG_ARG_CNT => {
                    format!("  mv a{}, t0\n", idx)
                }
                n => {
                    let offset = (n - REG_ARG_CNT) * 4;
                    format!("  sw t0, {}(sp)\n", offset)
                }
            };
            asm.push_str(&instr);
        });

        let callee = ctx.program.unwrap().func(self.callee());
        let callee_name = callee.name().trim_start_matches(['@', '%']);
        asm.push_str(&format!("  call {}\n", callee_name));

        match callee.ty().kind() {
            TypeKind::Function(_, ret) => {
                if !ret.is_unit() {
                    let offset = ctx.symbols.get(&id).unwrap();
                    asm.push_str(&format!("  sw a0, {}(sp)\n", offset));
                }
            }
            _ => unreachable!(),
        }
        asm.push_str("  mv t0, a0\n");
    }
}

impl GenerateAsm for koopa::ir::values::FuncArgRef {
    fn generate(&self, asm: &mut String, _fn_data: Option<&FunctionData>, ctx: &mut AsmContext) {
        let id = ctx.id.unwrap();
        let offset = ctx
            .symbols
            .get(&id)
            .expect(format!("Function argument offset not found for {:?}", id).as_str());

        let instr = match self.index() {
            n if n < REG_ARG_CNT => format!("  mv t0, a{}\n", n),
            n => {
                let arg_offset = (n - REG_ARG_CNT) * 4;
                format!("  lw t0, {}(s0)\n", arg_offset)
            }
        };
        asm.push_str(&instr);
        asm.push_str(&format!("  sw t0, {}(sp)\n", offset));
    }
}

impl GenerateAsm for koopa::ir::values::GlobalAlloc {
    fn generate(&self, asm: &mut String, _: Option<&FunctionData>, ctx: &mut AsmContext) {
        let id = ctx.id.unwrap();
        let instr = ctx.program.unwrap().borrow_value(id);
        let name = instr
            .name()
            .as_ref()
            .unwrap()
            .trim_start_matches(['@', '%']);
        println!("Global var alloc: {}: {:?}", name, instr.ty());
        let size = instr.ty().size();
        let val = match instr.kind() {
            ValueKind::GlobalAlloc(alloc) => {
                let allocator = alloc.init();
                let init_val = ctx.program.unwrap().borrow_value(allocator);
                match init_val.kind() {
                    ValueKind::Integer(i) => format!(".word {}", i.value()),
                    ValueKind::ZeroInit(_) => format!(".zero {}", size),
                    _ => unreachable!(),
                }
            }
            _ => unreachable!(),
        };

        asm.push_str("\n  .data\n");
        asm.push_str(&format!("  .global {}\n", name));
        asm.push_str(&format!("{}:\n", name));
        asm.push_str(&format!("  {}\n", val));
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
