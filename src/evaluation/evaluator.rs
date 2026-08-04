use std::{cell::RefCell, collections::HashMap, rc::Rc};

use crate::{
    evaluation::{
        builtins::BUILTINS,
        object::{self, Enviroment, Object},
    },
    parser::ast::{self, Expression, HashLiteral, Node, Statement},
};

fn new_error(message: String) -> Object {
    Object::Error(message)
}

fn is_error(obj: &Object) -> bool {
    matches!(obj, Object::Error(_))
}

pub fn eval(node: Node, env: &Rc<RefCell<object::Enviroment>>) -> Object {
    match node {
        Node::Program(p) => eval_program(p, env),
        Node::Statement(s) => match s {
            Statement::Expression(e) => match e.expression {
                Some(expression) => eval(Node::Expression(expression), env),
                None => Object::Null,
            },
            Statement::Block(b) => eval_block_statement(b, env),
            Statement::Return(r) => {
                let val = match r.return_value {
                    Some(ret) => eval(Node::Expression(ret), env),
                    None => new_error("No return message was given.".to_string()),
                };
                if is_error(&val) {
                    val
                } else {
                    Object::Return(Box::new(val))
                }
            }
            Statement::Let(l) => match l.value {
                Some(v) => {
                    let val = eval(Node::Expression(v), env);
                    if is_error(&val) {
                        val
                    } else {
                        env.borrow_mut().set(&l.name.value, val);
                        Object::Null
                    }
                }
                None => Object::Null,
            },
        },
        Node::Expression(e) => match e {
            Expression::IntegerLiteral(i) => Object::Integer(i.value),
            Expression::Boolean(b) => Object::Boolean(b.value),
            Expression::Prefix(p) => match *p.right {
                Some(r) => {
                    let right = eval(Node::Expression(r), env);
                    if is_error(&right) {
                        right
                    } else {
                        eval_prefix_expression(&p.operator, right)
                    }
                }
                None => Object::Null,
            },
            Expression::Infix(i) => {
                let left = eval(Node::Expression(*i.left), env);
                if is_error(&left) {
                    return left;
                }

                let right = eval(Node::Expression(*i.right), env);
                if is_error(&right) {
                    return right;
                }

                eval_infix_expression(&i.operator, &left, &right)
            }
            Expression::If(if_expr) => eval_if_expression(if_expr, env),
            Expression::Identifier(i) => eval_identifier(i, &env),
            Expression::FunctionLiteral(f) => Object::Function(object::Function {
                parameters: f.parameters,
                body: f.body.unwrap(),
                env: Rc::clone(env),
            }),
            Expression::Call(c) => {
                let function = eval(Node::Expression(*c.function), &env);
                if is_error(&function) {
                    return function;
                }

                let args = eval_expression(c.arguments, &env);
                if args.len() == 1 && is_error(&args[0]) {
                    args[0].clone()
                } else {
                    apply_function(function, args)
                }
            }
            Expression::String(s) => Object::String(s.value),
            Expression::Array(arr) => {
                let elements = eval_expression(arr.elements, env);
                if elements.len() == 1 && is_error(&elements[0]) {
                    elements[0].clone()
                } else {
                    Object::Array(elements)
                }
            }
            Expression::Index(i) => {
                let left = eval(Node::Expression(*i.left), env);
                if is_error(&left) {
                    return left;
                }
                let index = eval(Node::Expression(*i.index), env);
                if is_error(&index) {
                    return index;
                }

                eval_index_expression(left, index)
            }
            Expression::Hash(h) => eval_hash_literal(h, env),
        },
    }
}

fn eval_program(program: ast::Program, env: &Rc<RefCell<object::Enviroment>>) -> Object {
    let mut result: Object = Object::Null;

    for statement in program.statements.into_iter() {
        result = eval(Node::Statement(statement), env);
        match result {
            Object::Return(return_value) => return *return_value,
            Object::Error(err) => return Object::Error(err),
            _ => continue,
        }
    }

    result
}

fn eval_index_expression(left: Object, index: Object) -> Object {
    match (&left, &index) {
        (Object::Array(arr), Object::Integer(i)) => eval_array_index_expression(arr, *i),
        (Object::Hash(hash), _) => eval_hash_index_expression(hash, index),
        _ => new_error(format!("index operator not supported: {left}")),
    }
}

fn eval_hash_index_expression(hash: &HashMap<object::Hashable, Object>, key: Object) -> Object {
    let key_str = format!("{key}");
    let hash_key: object::Hashable = match key.try_into() {
        Ok(hash_key) => hash_key,
        Err(_) => return new_error(format!("unusable as hash key: {key_str}")),
    };

    match hash.get(&hash_key) {
        Some(pair) => pair.clone(),
        None => Object::Null,
    }
}

fn eval_hash_literal(hash: HashLiteral, env: &Rc<RefCell<object::Enviroment>>) -> Object {
    let mut pairs = HashMap::new();

    for hash_pairs in hash.pairs.iter() {
        let key = eval(Node::Expression(hash_pairs.key.clone()), env);
        if is_error(&key) {
            return key;
        }

        let key_str = format!("{key}");
        let hash_key: object::Hashable = match key.try_into() {
            Ok(hash_key) => hash_key,
            Err(_) => return new_error(format!("unusable as hash key: {key_str}")),
        };

        let value = eval(Node::Expression(hash_pairs.value.clone()), env);
        if is_error(&value) {
            return value;
        }

        pairs.insert(hash_key, value);
    }

    Object::Hash(pairs)
}

fn eval_array_index_expression(array: &Vec<Object>, index: i64) -> Object {
    let max = array.len() as i64 - 1;

    if index < 0 || index > max {
        Object::Null
    } else {
        array[index as usize].clone()
    }
}

fn eval_block_statement(
    block: ast::BlockStatement,
    env: &Rc<RefCell<object::Enviroment>>,
) -> Object {
    let mut result: Object = Object::Null;

    for statement in block.statements.into_iter() {
        result = eval(Node::Statement(statement), env);
        if matches!(result, Object::Return(_)) || matches!(result, Object::Error(_)) {
            return result;
        }
    }

    result
}

fn eval_identifier(node: ast::Identifier, env: &Rc<RefCell<object::Enviroment>>) -> Object {
    let e = env.borrow();
    let val = e.get(&node.value);
    match val {
        Some(v) => v.clone(),
        None => match BUILTINS.with(|b| b.get(node.value.as_ref()).cloned()) {
            Some(f) => f.clone(),
            None => new_error(format!("identifier not found: {}", node.value)),
        },
    }
}

fn eval_expression(
    exps: Vec<ast::Expression>,
    env: &Rc<RefCell<object::Enviroment>>,
) -> Vec<Object> {
    let mut result = vec![];
    for e in exps.into_iter() {
        let evaluated = eval(Node::Expression(e), env);
        if is_error(&evaluated) {
            return vec![evaluated];
        }
        result.push(evaluated);
    }
    result
}

fn apply_function(func: Object, args: Vec<Object>) -> Object {
    match func {
        Object::Function(f) => {
            let extended_env = extended_function_env(&f, args);
            let evaluated = eval(
                Node::Statement(Statement::Block(f.body)),
                &Rc::new(RefCell::new(extended_env)),
            );
            unwrapped_return_value(evaluated)
        }
        Object::BuiltIn(b) => b(args),
        _ => new_error(format!("not a function: {}", func)),
    }
}

fn extended_function_env(func: &object::Function, args: Vec<Object>) -> object::Enviroment {
    let mut env = Enviroment::new_enclosed_enviroment(&func.env);
    for (i, param) in func.parameters.iter().enumerate() {
        env.set(&param.value, args[i].clone());
    }
    env
}

fn unwrapped_return_value(obj: Object) -> Object {
    if let Object::Return(return_value) = obj {
        *return_value
    } else {
        obj
    }
}

fn eval_if_expression(ie: ast::IfExpression, env: &Rc<RefCell<object::Enviroment>>) -> Object {
    let condition = eval(Node::Expression(*ie.condition), env);

    if is_error(&condition) {
        return condition;
    }

    if is_truthy(condition) {
        eval(Node::Statement(Statement::Block(ie.consequence)), env)
    } else if let Some(alt) = ie.alternative {
        eval(Node::Statement(Statement::Block(alt)), env)
    } else {
        Object::Null
    }
}

fn is_truthy(obj: Object) -> bool {
    match obj {
        Object::Null => false,
        Object::Boolean(true) => true,
        Object::Boolean(false) => false,
        _ => true,
    }
}

fn eval_infix_expression(operator: &str, left: &Object, right: &Object) -> Object {
    match (left, right) {
        (Object::Integer(l), Object::Integer(r)) => eval_integer_infix_expression(operator, l, r),
        (Object::Boolean(l), Object::Boolean(r)) => match operator {
            "==" => Object::Boolean(l == r),
            "!=" => Object::Boolean(l != r),
            _ => new_error(format!("type mismatch: {left} {operator} {right}")),
        },
        (Object::String(l), Object::String(r)) => {
            eval_string_infix_expression(operator, l, r, left, right)
        }
        _ => new_error(format!("type mismatch: {left} {operator} {right}")),
    }
}

fn eval_prefix_expression(operator: &str, right: Object) -> Object {
    match operator {
        "!" => eval_bang_operator_expression(right),
        "-" => eval_minus_prefix_expression(right),
        _ => new_error(format!("unknown operator: {operator} {right}")),
    }
}

fn eval_string_infix_expression(
    operator: &str,
    left: &str,
    right: &str,
    left_obj: &Object,
    right_obj: &Object,
) -> Object {
    match operator {
        "+" => Object::String(format!("{}{}", left, right)),
        _ => new_error(format!(
            "unknown operator: {left_obj} {operator} {right_obj}"
        )),
    }
}

fn eval_integer_infix_expression(operator: &str, left: &i64, right: &i64) -> Object {
    match operator {
        "+" => Object::Integer(left + right),
        "-" => Object::Integer(left - right),
        "*" => Object::Integer(left * right),
        "/" => Object::Integer(left / right),
        "<" => Object::Boolean(left < right),
        ">" => Object::Boolean(left > right),
        "==" => Object::Boolean(left == right),
        "!=" => Object::Boolean(left != right),
        _ => new_error(format!("unknown operator: {left} {operator} {right}")),
    }
}

fn eval_minus_prefix_expression(right: Object) -> Object {
    match right {
        Object::Integer(i) => Object::Integer(-i),
        _ => new_error(format!("unknown operator: -{right}")),
    }
}

fn eval_bang_operator_expression(right: Object) -> Object {
    let true_stmt = Object::Boolean(true);
    let false_stmt = Object::Boolean(false);

    match right {
        Object::Boolean(b) => match b {
            true => false_stmt,
            false => true_stmt,
        },
        Object::Null => true_stmt,
        _ => false_stmt,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use crate::{
        evaluation::object::{Hashable, Object},
        lexer::lexer::Lexer,
        parser::{ast::Node, parser::Parser},
    };

    use super::*;

    fn test_eval(input: &str) -> Object {
        let l = Lexer::new(input);
        let mut p = Parser::new(l);
        let program = p.parse_program().expect("Program Is None");
        let env = object::Enviroment::new();

        eval(Node::Program(program), &Rc::new(RefCell::new(env)))
    }

    fn test_integer_object(obj: &Object, expected: &i64) {
        assert!(matches!(obj, Object::Integer(_)), "Object is not Integer");
        if let Object::Integer(result) = obj {
            assert_eq!(result, expected)
        }
    }

    fn test_boolean_object(obj: Object, expected: bool) {
        assert!(matches!(obj, Object::Boolean(_)), "Object is not Integer");
        if let Object::Boolean(result) = obj {
            assert_eq!(result, expected)
        }
    }

    fn test_null_object(obj: Object) {
        assert!(matches!(obj, Object::Null), "object is not NULL.")
    }

    #[test]
    fn test_eval_integer_expression() {
        struct TestCase<'a> {
            input: &'a str,
            expected: i64,
        }

        let test: [TestCase; 15] = [
            TestCase {
                input: "5",
                expected: 5,
            },
            TestCase {
                input: "10",
                expected: 10,
            },
            TestCase {
                input: "-5",
                expected: -5,
            },
            TestCase {
                input: "-10",
                expected: -10,
            },
            TestCase {
                input: "5 + 5 + 5 + 5 - 10",
                expected: 10,
            },
            TestCase {
                input: "2 * 2 * 2 * 2 * 2",
                expected: 32,
            },
            TestCase {
                input: "-50 + 100 + -50",
                expected: 0,
            },
            TestCase {
                input: "5 * 2 + 10",
                expected: 20,
            },
            TestCase {
                input: "5 + 2 * 10",
                expected: 25,
            },
            TestCase {
                input: "20 + 2 * -10",
                expected: 0,
            },
            TestCase {
                input: "50 / 2 * 2 + 10",
                expected: 60,
            },
            TestCase {
                input: "2 * (5 + 10)",
                expected: 30,
            },
            TestCase {
                input: "3 * 3 * 3 + 10",
                expected: 37,
            },
            TestCase {
                input: "3 * (3 * 3) + 10",
                expected: 37,
            },
            TestCase {
                input: "(5 + 10 * 2 + 15 / 3) * 2 + -10",
                expected: 50,
            },
        ];

        for tt in test.iter() {
            let evaluated = test_eval(tt.input);
            test_integer_object(&evaluated, &tt.expected);
        }
    }

    #[test]
    fn test_eval_boolean_expression() {
        struct TestCase<'a> {
            input: &'a str,
            expected: bool,
        }

        let test: [TestCase; 17] = [
            TestCase {
                input: "true",
                expected: true,
            },
            TestCase {
                input: "false",
                expected: false,
            },
            TestCase {
                input: "1 < 2",
                expected: true,
            },
            TestCase {
                input: "1 > 2",
                expected: false,
            },
            TestCase {
                input: "1 < 1",
                expected: false,
            },
            TestCase {
                input: "1 == 1",
                expected: true,
            },
            TestCase {
                input: "1 != 1",
                expected: false,
            },
            TestCase {
                input: "1 == 2",
                expected: false,
            },
            TestCase {
                input: "1 != 2",
                expected: true,
            },
            TestCase {
                input: "true == true",
                expected: true,
            },
            TestCase {
                input: "false == false",
                expected: true,
            },
            TestCase {
                input: "true == false",
                expected: false,
            },
            TestCase {
                input: "true != false",
                expected: true,
            },
            TestCase {
                input: "(1 < 2) == true",
                expected: true,
            },
            TestCase {
                input: "(1 < 2) == false",
                expected: false,
            },
            TestCase {
                input: "(1 > 2) == true",
                expected: false,
            },
            TestCase {
                input: "(1 > 2) == false",
                expected: true,
            },
        ];

        for tt in test.iter() {
            let evaluated = test_eval(tt.input);
            test_boolean_object(evaluated, tt.expected);
        }
    }

    #[test]
    fn test_bang_operator() {
        struct TestCase<'a> {
            input: &'a str,
            expected: bool,
        }

        let test: [TestCase; 6] = [
            TestCase {
                input: "!true",
                expected: false,
            },
            TestCase {
                input: "!false",
                expected: true,
            },
            TestCase {
                input: "!5",
                expected: false,
            },
            TestCase {
                input: "!!true",
                expected: true,
            },
            TestCase {
                input: "!!false",
                expected: false,
            },
            TestCase {
                input: "!!5",
                expected: true,
            },
        ];

        for tt in test.iter() {
            let evaluated = test_eval(tt.input);
            test_boolean_object(evaluated, tt.expected);
        }
    }

    #[test]
    fn test_if_else_expression() {
        struct TestCase<'a> {
            input: &'a str,
            expected: Object,
        }

        let test: [TestCase; 8] = [
            TestCase {
                input: "if (true) { 10 }",
                expected: Object::Integer(10),
            },
            TestCase {
                input: "if (false) { 10 }",
                expected: Object::Null,
            },
            TestCase {
                input: "if (1) { 10 }",
                expected: Object::Integer(10),
            },
            TestCase {
                input: "if (1 < 2) { 10 }",
                expected: Object::Integer(10),
            },
            TestCase {
                input: "if (1 > 2) { 10 }",
                expected: Object::Null,
            },
            TestCase {
                input: "if (1 > 2) { 10 } else { 20 }",
                expected: Object::Integer(20),
            },
            TestCase {
                input: "if (1 < 2) { 10 } else { 20 }",
                expected: Object::Integer(10),
            },
            TestCase {
                input: "
                if (10 > 1) {
                    if (10 > 1) {
                        return 10;
                    }
                    return 1;
                }
                ",
                expected: Object::Integer(10),
            },
        ];

        for tt in test.iter() {
            let evaluated = test_eval(tt.input);
            match &tt.expected {
                Object::Integer(i) => test_integer_object(&evaluated, i),
                _ => test_null_object(evaluated),
            }
        }
    }

    #[test]
    fn test_return_statement() {
        struct TestCase<'a> {
            input: &'a str,
            expected: i64,
        }

        let test: [TestCase; 4] = [
            TestCase {
                input: "return 10;",
                expected: 10,
            },
            TestCase {
                input: "return 10; 9;",
                expected: 10,
            },
            TestCase {
                input: "return 2 * 5; 9;",
                expected: 10,
            },
            TestCase {
                input: "9; return 2 * 5; 9;",
                expected: 10,
            },
        ];

        for tt in test.iter() {
            let evaluated = test_eval(tt.input);
            test_integer_object(&evaluated, &tt.expected);
        }
    }

    #[test]
    fn test_error_handling() {
        struct TestCase<'a> {
            input: &'a str,
            expected: &'a str,
        }

        let test: [TestCase; 10] = [
            TestCase {
                input: "5 + true;",
                expected: "type mismatch: INTEGER + BOOLEAN",
            },
            TestCase {
                input: "5 + true; 5;",
                expected: "type mismatch: INTEGER + BOOLEAN",
            },
            TestCase {
                input: "-true",
                expected: "unknown operator: -BOOLEAN",
            },
            TestCase {
                input: "true + false;",
                expected: "type mismatch: BOOLEAN + BOOLEAN",
            },
            TestCase {
                input: "5; true + false; 5",
                expected: "type mismatch: BOOLEAN + BOOLEAN",
            },
            TestCase {
                input: "if (10 > 1) { true + false; }",
                expected: "type mismatch: BOOLEAN + BOOLEAN",
            },
            TestCase {
                input: "
                if (10 > 1) {
                    if (10 > 1) {
                        return true + false;
                    }
                    return 1;
                }
                ",
                expected: "type mismatch: BOOLEAN + BOOLEAN",
            },
            TestCase {
                input: "foobar",
                expected: "identifier not found: foobar",
            },
            TestCase {
                input: r#""Hello" - "World""#,
                expected: "unknown operator: STRING - STRING",
            },
            TestCase {
                input: r#"{"name": "Monkey"}[fn(x) { x }];"#,
                expected: "unusable as hash key: FUNCTION",
            },
        ];

        for tt in test.iter() {
            let evaluation = test_eval(tt.input);
            assert!(
                matches!(evaluation, Object::Error(_)),
                "No error object returned."
            );

            if let Object::Error(err) = evaluation {
                assert_eq!(err, tt.expected, "Wrong error message.")
            }
        }
    }

    #[test]
    fn test_let_statement() {
        struct TestCase<'a> {
            input: &'a str,
            expected: i64,
        }

        let test: [TestCase; 4] = [
            TestCase {
                input: "let a = 5; a;",
                expected: 5,
            },
            TestCase {
                input: "let a = 5 * 5; a;",
                expected: 25,
            },
            TestCase {
                input: "let a = 5; let b = a; b;",
                expected: 5,
            },
            TestCase {
                input: "let a = 5; let b = a; let c = a + b + 5; c;",
                expected: 15,
            },
        ];

        for tt in test.iter() {
            test_integer_object(&test_eval(tt.input), &tt.expected);
        }
    }

    #[test]
    fn test_function_object() {
        let input = "fn(x) {x + 2;};";

        let evaluated = test_eval(input);
        assert!(
            matches!(evaluated, Object::Function(_)),
            "object is not Function."
        );

        if let Object::Function(func) = evaluated {
            assert!(func.parameters.len() == 1, "function has wrong parameters.");
            assert!(
                func.parameters[0].string() == "x",
                "parameter is not 'x'. got {}.",
                func.parameters[0]
            );

            let expected_body = "(x + 2)";
            assert!(
                func.body.string() == expected_body,
                "body is not {expected_body}. got={}",
                func.body.string()
            )
        }
    }

    #[test]
    fn test_function_application() {
        struct TestCase<'a> {
            input: &'a str,
            expected: i64,
        }

        let test: [TestCase; 6] = [
            TestCase {
                input: "let identity = fn(x) { x; }; identity(5);",
                expected: 5,
            },
            TestCase {
                input: "let identity = fn(x) { return x; }; identity(5);",
                expected: 5,
            },
            TestCase {
                input: "let double = fn(x) { x * 2; }; double(5);",
                expected: 10,
            },
            TestCase {
                input: "let add = fn(x, y) { x + y; }; add(5, 5);",
                expected: 10,
            },
            TestCase {
                input: "let add = fn(x, y) { x + y; }; add(5 + 5, add(5, 5));",
                expected: 20,
            },
            TestCase {
                input: "let identity = fn(x) { x; }; identity(5);",
                expected: 5,
            },
        ];

        for tt in test.iter() {
            test_integer_object(&test_eval(tt.input), &tt.expected);
        }
    }

    #[test]
    fn test_string_literal() {
        let input = "\"Hello World!\"";
        let evaluated = test_eval(input);
        match evaluated {
            Object::String(s) => assert_eq!(s, "Hello World!", "String has wrong value. got={}", s),
            _ => panic!("object is not String. got={}", evaluated),
        }
    }

    #[test]
    fn test_string_concatenation() {
        let input = r#""Hello" + " " + "World!""#;
        let evaluated = test_eval(input);
        match evaluated {
            Object::String(s) => assert_eq!(s, "Hello World!", "String has wrong value. got={}", s),
            _ => panic!("object is not String. got={}", evaluated),
        }
    }

    #[test]
    fn test_builtin_function() {
        struct TestCase<'a> {
            input: &'a str,
            expected: Object,
        }
        let tests: [TestCase; 5] = [
            TestCase {
                input: r#"len("")"#,
                expected: Object::Integer(0),
            },
            TestCase {
                input: r#"len("four")"#,
                expected: Object::Integer(4),
            },
            TestCase {
                input: r#"len("hello world")"#,
                expected: Object::Integer(11),
            },
            TestCase {
                input: "len(1)",
                expected: Object::Error("argument to `len` not supported, got INTEGER".to_string()),
            },
            TestCase {
                input: r#"len("one", "two")"#,
                expected: Object::Error("wrong number of arguments. got=2, want=1".to_string()),
            },
        ];

        for tt in tests.iter() {
            let evaluated = test_eval(tt.input);
            match &tt.expected {
                Object::Integer(i) => test_integer_object(&evaluated, i),
                Object::Error(e) => match &tt.expected {
                    Object::Error(ee) => {
                        assert_eq!(ee, e, "wrong error message. expected=`{}`, got=`{}`", ee, e)
                    }
                    _ => panic!("Expected was not an error"),
                },
                _ => panic!("Return unexpected object: {}", tt.expected),
            }
        }
    }

    #[test]
    fn test_array_literal() {
        let input = "[1, 2 * 2, 3 + 3]";

        let evaluated = test_eval(input);

        match evaluated {
            Object::Array(arr) => {
                assert_eq!(
                    arr.len(),
                    3,
                    "array has wrong num of elements. got={}",
                    arr.len()
                );
                test_integer_object(&arr[0], &1);
                test_integer_object(&arr[1], &4);
                test_integer_object(&arr[2], &6);
            }
            _ => panic!("Evaluated in not Array"),
        }
    }

    #[test]
    fn test_array_index_expressions() {
        struct TestCase<'a> {
            input: &'a str,
            expected: Object,
        }

        let test: [TestCase; 10] = [
            TestCase {
                input: "[1, 2, 3][0]",
                expected: Object::Integer(1),
            },
            TestCase {
                input: "[1, 2, 3][1]",
                expected: Object::Integer(2),
            },
            TestCase {
                input: "[1, 2, 3][2]",
                expected: Object::Integer(3),
            },
            TestCase {
                input: "let i = 0; [1][i];",
                expected: Object::Integer(1),
            },
            TestCase {
                input: "[1, 2, 3][1 + 1];",
                expected: Object::Integer(3),
            },
            TestCase {
                input: "let myArray = [1, 2, 3]; myArray[2];",
                expected: Object::Integer(3),
            },
            TestCase {
                input: "let myArray = [1, 2, 3]; myArray[0] + myArray[1] + myArray[2];",
                expected: Object::Integer(6),
            },
            TestCase {
                input: "let myArray = [1, 2, 3]; let i = myArray[0]; myArray[i]",
                expected: Object::Integer(2),
            },
            TestCase {
                input: "[1, 2, 3][3]",
                expected: Object::Null,
            },
            TestCase {
                input: "[1, 2, 3][-1]",
                expected: Object::Null,
            },
        ];

        for tt in test.iter() {
            let evaluated = test_eval(tt.input);
            match &tt.expected {
                Object::Integer(i) => test_integer_object(&evaluated, i),
                _ => test_null_object(evaluated),
            }
        }
    }

    #[test]
    fn test_hash_literals() {
        let input = "let two = \"two\";
        {
        \"one\": 10 - 9,
        two: 1 + 1,
        \"thr\" + \"ee\": 6 / 2,
        4: 4,
        true: 5,
        false: 6
        }";

        let evaluated = test_eval(input);

        match evaluated {
            Object::Hash(result) => {
                let expected = HashMap::from([
                    (Hashable::String("one".to_string()), 1),
                    (Hashable::String("two".to_string()), 2),
                    (Hashable::String("three".to_string()), 3),
                    (Hashable::Integer(4), 4),
                    (Hashable::Boolean(true), 5),
                    (Hashable::Boolean(false), 6),
                ]);

                for (expected_key, expected_value) in expected.iter() {
                    let pair = result
                        .get(expected_key)
                        .expect("no pair for given key in Pairs");
                    test_integer_object(pair, expected_value);
                }
            }
            _ => panic!("Eval didn't return Hash."),
        }
    }

    #[test]
    fn test_hash_index_expression() {
        struct TestCase<'a> {
            input: &'a str,
            expected: Object,
        }

        let test: [TestCase; 7] = [
            TestCase {
                input: "{\"foo\": 5}[\"foo\"]",
                expected: Object::Integer(5),
            },
            TestCase {
                input: "{\"foo\": 5}[\"bar\"]",
                expected: Object::Null,
            },
            TestCase {
                input: "let key = \"foo\"; {\"foo\": 5}[key]",
                expected: Object::Integer(5),
            },
            TestCase {
                input: "{}[\"foo\"]",
                expected: Object::Null,
            },
            TestCase {
                input: "{5: 5}[5]",
                expected: Object::Integer(5),
            },
            TestCase {
                input: "{true:5}[true]",
                expected: Object::Integer(5),
            },
            TestCase {
                input: "{false: 5}[false]",
                expected: Object::Integer(5),
            },
        ];

        for tt in test.iter() {
            let evaluated = test_eval(tt.input);
            match &tt.expected {
                Object::Integer(i) => test_integer_object(&evaluated, i),
                _ => test_null_object(evaluated),
            }
        }
    }
}
