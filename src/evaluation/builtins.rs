use std::collections::HashMap;

use crate::evaluation::object::Object;

thread_local! {
    pub static BUILTINS: HashMap<&'static str, Object> = {
        let mut map = HashMap::new();
        map.insert(
            "len",
            Object::BuiltIn(|args: Vec<Object>| -> Object {
                if args.len() != 1 {
                    Object::Error(format!(
                        "wrong number of arguments. got={}, want=1",
                        args.len()
                    ))
                } else {
                    match &args[0] {
                        Object::Array(arr) => Object::Integer(arr.len() as i64),
                        Object::String(s) => Object::Integer(s.len() as i64),
                        def => Object::Error(format!("argument to `len` not supported, got {def}")),
                    }
                }
            }),
        );
        map.insert(
            "first",
            Object::BuiltIn(|args: Vec<Object>| -> Object {
                if args.len() != 1 {
                    Object::Error(format!(
                        "wrong number of arguments. got={}, want=1",
                        args.len()
                    ))
                } else {
                    match &args[0] {
                        Object::Array(arr) => match arr.first() {
                            Some(element) => element.clone(),
                            None => Object::Null,
                        },
                        def => Object::Error(format!(
                            "argument to `first` not supported, must be ARRAY, got {def}"
                        )),
                    }
                }
            }),
        );
        map.insert(
            "last",
            Object::BuiltIn(|args: Vec<Object>| -> Object {
                if args.len() != 1 {
                    Object::Error(format!(
                        "wrong number of arguments. got={}, want=1",
                        args.len()
                    ))
                } else {
                    match &args[0] {
                        Object::Array(arr) => match arr.last() {
                            Some(element) => element.clone(),
                            None => Object::Null,
                        },
                        def => Object::Error(format!(
                            "argument to `first` not supported, must be ARRAY, got {def}"
                        )),
                    }
                }
            }),
        );
        map.insert(
            "rest",
            Object::BuiltIn(|args: Vec<Object>| -> Object {
                if args.len() != 1 {
                    Object::Error(format!(
                        "wrong number of arguments. got={}, want=1",
                        args.len()
                    ))
                } else {
                    match &args[0] {
                        Object::Array(arr) => Object::Array(arr[1..].to_vec()),
                        def => Object::Error(format!(
                            "argument to `first` not supported, must be ARRAY, got {def}"
                        )),
                    }
                }
            }),
        );
        map.insert(
            "push",
            Object::BuiltIn(|args: Vec<Object>| -> Object {
                if args.len() != 2 {
                    Object::Error(format!(
                        "wrong number of arguments. got={}, want=2",
                        args.len()
                    ))
                } else {
                    match &args[0] {
                        Object::Array(arr) => {
                            let mut new_elements = arr.clone();
                            new_elements.push(args[1].clone());
                            Object::Array(new_elements)
                        }
                        def => Object::Error(format!(
                            "argument to `first` not supported, must be ARRAY, got {def}"
                        )),
                    }
                }
            }),
        );
        map.insert(
            "puts",
            Object::BuiltIn(|args: Vec<Object>| -> Object {
                println!(
                    "{}",
                    args.iter()
                        .map(|a| a.inspect())
                        .collect::<Vec<_>>()
                        .join("\n")
                );
                Object::Null
            }),
        );
        map
    };
}
