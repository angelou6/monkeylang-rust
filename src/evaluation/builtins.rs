use std::{collections::HashMap, sync::LazyLock};

use crate::evaluation::object::{self, Object};

pub static BUILTINS: LazyLock<HashMap<&'static str, object::BuiltIn>> = LazyLock::new(|| {
    let mut map = HashMap::new();
    map.insert(
        "len",
        object::BuiltIn {
            func: |args: Vec<Object>| -> Object {
                if args.len() != 1 {
                    Object::Error(object::Error {
                        message: format!("wrong number of arguments. got={}, want=1", args.len()),
                    })
                } else {
                    match &args[0] {
                        Object::Array(arr) => Object::Integer(object::Integer {
                            value: arr.elements.len() as i64,
                        }),
                        Object::String(s) => Object::Integer(object::Integer {
                            value: s.value.len() as i64,
                        }),
                        def => Object::Error(object::Error {
                            message: format!("argument to `len` not supported, got {def}"),
                        }),
                    }
                }
            },
        },
    );
    map.insert(
        "first",
        object::BuiltIn {
            func: |args: Vec<Object>| -> Object {
                if args.len() != 1 {
                    Object::Error(object::Error {
                        message: format!("wrong number of arguments. got={}, want=1", args.len()),
                    })
                } else {
                    match &args[0] {
                        Object::Array(arr) => match arr.elements.first() {
                            Some(element) => element.clone(),
                            None => Object::Null(object::Null),
                        },
                        def => Object::Error(object::Error {
                            message: format!(
                                "argument to `first` not supported, must be ARRAY, got {def}"
                            ),
                        }),
                    }
                }
            },
        },
    );
    map.insert(
        "last",
        object::BuiltIn {
            func: |args: Vec<Object>| -> Object {
                if args.len() != 1 {
                    Object::Error(object::Error {
                        message: format!("wrong number of arguments. got={}, want=1", args.len()),
                    })
                } else {
                    match &args[0] {
                        Object::Array(arr) => match arr.elements.last() {
                            Some(element) => element.clone(),
                            None => Object::Null(object::Null),
                        },
                        def => Object::Error(object::Error {
                            message: format!(
                                "argument to `first` not supported, must be ARRAY, got {def}"
                            ),
                        }),
                    }
                }
            },
        },
    );
    map.insert(
        "rest",
        object::BuiltIn {
            func: |args: Vec<Object>| -> Object {
                if args.len() != 1 {
                    Object::Error(object::Error {
                        message: format!("wrong number of arguments. got={}, want=1", args.len()),
                    })
                } else {
                    match &args[0] {
                        Object::Array(arr) => Object::Array(object::Array {
                            elements: arr.elements[1..].to_vec(),
                        }),
                        def => Object::Error(object::Error {
                            message: format!(
                                "argument to `first` not supported, must be ARRAY, got {def}"
                            ),
                        }),
                    }
                }
            },
        },
    );
    map.insert(
        "push",
        object::BuiltIn {
            func: |args: Vec<Object>| -> Object {
                if args.len() != 2 {
                    Object::Error(object::Error {
                        message: format!("wrong number of arguments. got={}, want=2", args.len()),
                    })
                } else {
                    match &args[0] {
                        Object::Array(arr) => {
                            let mut new_elements = arr.elements.clone();
                            new_elements.push(args[1].clone());
                            Object::Array(object::Array {
                                elements: new_elements,
                            })
                        }
                        def => Object::Error(object::Error {
                            message: format!(
                                "argument to `first` not supported, must be ARRAY, got {def}"
                            ),
                        }),
                    }
                }
            },
        },
    );
    map.insert(
        "puts",
        object::BuiltIn {
            func: |args: Vec<Object>| -> Object {
                println!(
                    "{}",
                    args.iter()
                        .map(|a| a.inspect())
                        .collect::<Vec<_>>()
                        .join("\n")
                );
                Object::Null(object::Null)
            },
        },
    );
    map
});
