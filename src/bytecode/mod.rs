use std::collections::HashMap;

enum OpCode {}

enum Value {
    Int(i64),
    Float(f64),
    String(String),
    Bool(bool),
    Object { fields: HashMap<String, Value> },
}

struct VirtualMachine {
    pc: usize,
    stack: Vec<Value>,
}
