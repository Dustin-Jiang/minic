use koopa::ir::*;

#[derive(Debug, Clone, Copy)]
pub enum Symbol {
    Const(i32),
    Var(Value),
}

pub type SymbolTable = std::collections::HashMap<String, Symbol>;
pub type FuncTable = std::collections::HashMap<String, Function>;

#[derive(Debug)]
pub struct SymbolMap {
    map: Vec<SymbolTable>,
}

impl SymbolMap {
    pub fn new() -> Self {
        SymbolMap {
            map: vec![SymbolTable::new()],
        }
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    fn top_mut(&mut self) -> &mut SymbolTable {
        self.map.last_mut().unwrap()
    }

    pub fn insert(&mut self, name: String, symbol: Symbol) {
        self.top_mut().insert(name, symbol);
    }

    pub fn get(&self, name: &str) -> Option<&Symbol> {
        for table in self.map.iter().rev() {
            if let Some(symbol) = table.get(name) {
                return Some(symbol);
            }
        }
        None
    }

    pub fn get_local(&self, name: &str) -> Option<&Symbol> {
        self.map.last().unwrap().get(name)
    }

    pub fn push_scope(&mut self) {
        self.map.push(SymbolTable::new());
    }

    pub fn pop_scope(&mut self) {
        self.map.pop();
    }
}
