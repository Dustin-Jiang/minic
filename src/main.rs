use asm::GenerateAsm;
use koopa::back::KoopaGenerator;
use koopa::ir::Program;
use lalrpop_util::lalrpop_mod;
use std::env::args;
use std::fs::read_to_string;
use std::io::Result;

mod asm;
mod ast;

// 引用 lalrpop 生成的解析器
// 因为我们刚刚创建了 sysy.lalrpop, 所以模块名是 sysy
lalrpop_mod!(sysy);

fn main() -> Result<()> {
    // 解析命令行参数
    let mut args = args();
    args.next();
    let mode = args.next().unwrap();
    let input = args.next().unwrap();
    args.next();
    let output = args.next().unwrap();

    // 读取输入文件
    let input = read_to_string(input)?;

    // 调用 lalrpop 生成的 parser 解析输入文件
    let ast = sysy::CompUnitParser::new().parse(&input).unwrap();

    // 输出解析得到的 AST
    println!("{:#?}", ast);

    // 解析为Koopa IR
    let mut prog = Program::new();
    ast.dump(&mut prog, &mut ast::ctx::Ctx::new());

    match mode.as_str() {
        "-koopa" => output_ir(&prog, &output)?,
        "-riscv" => output_asm(&prog, &output)?,
        _ => panic!("Unknown mode: {}", mode),
    }

    Ok(())
}

fn output_ir(prog: &koopa::ir::Program, output: &str) -> Result<()> {
    // 输出到文件
    let ir_text = parse_ir(&prog);
    std::fs::write(output, ir_text)?;
    Ok(())
}

fn output_asm(prog: &koopa::ir::Program, output: &str) -> Result<()> {
    let mut asm = String::new();
    prog.generate(
        &mut asm,
        None,
        &mut asm::AsmContext {
            symbols: None,
            id: None,
            bb_labels: std::collections::HashMap::new(),
        },
    );
    println!("{}", asm);
    std::fs::write(output, asm)?;
    Ok(())
}

/// 解析为文本格式IR
fn parse_ir(prog: &koopa::ir::Program) -> String {
    let mut g = KoopaGenerator::new(Vec::new());
    g.generate_on(prog).unwrap();
    let text_form_ir = std::str::from_utf8(&g.writer()).unwrap().to_string();
    println!("{}", text_form_ir);
    text_form_ir
}
