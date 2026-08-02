use std::{cell::RefCell, rc::Rc};

use crate::{
    evaluation::object::{self, Enviroment, Object},
    parser::ast::{self, Expression, Node, Statement},
};

fn new_error(message: String) -> object::Error {
    object::Error { message: message }
}

fn is_error(obj: &Object) -> bool {
    matches!(obj, Object::Error(_))
}

pub fn eval(node: Node, env: &Rc<RefCell<object::Enviroment>>) -> Option<Object> {
    match node {
        Node::Program(p) => eval_program(p, env),
        Node::Statement(s) => match s {
            Statement::Expression(e) => match e.expression {
                Some(expression) => eval(Node::Expression(expression), env),
                None => None,
            },
            Statement::Block(b) => eval_block_statement(b, env),
            Statement::Return(r) => {
                let val = eval(Node::Expression(r.return_value?), env);
                match val {
                    Some(v) => {
                        if is_error(&v) {
                            Some(v)
                        } else {
                            Some(Object::Return(object::Return { value: Box::new(v) }))
                        }
                    }
                    None => None,
                }
            }
            Statement::Let(l) => match l.value {
                Some(v) => {
                    let val = eval(Node::Expression(v), env)?;
                    if is_error(&val) {
                        Some(val)
                    } else {
                        env.borrow_mut().set(&l.name.value, val);
                        None
                    }
                }
                None => None,
            },
        },
        Node::Expression(e) => match e {
            Expression::IntegerLiteral(i) => {
                Some(Object::Integer(object::Integer { value: i.value }))
            }
            Expression::Boolean(b) => Some(Object::Boolean(object::Boolean { value: b.value })),
            Expression::Prefix(p) => match *p.right {
                Some(r) => {
                    let right_val = eval(Node::Expression(r), env);
                    match right_val {
                        Some(right) => {
                            if is_error(&right) {
                                Some(right)
                            } else {
                                Some(eval_prefix_expression(&p.operator, right))
                            }
                        }
                        None => None,
                    }
                }
                None => None,
            },
            Expression::Infix(i) => {
                let left = eval(Node::Expression(*i.left), env)?;
                if is_error(&left) {
                    return Some(left);
                }

                let right = eval(Node::Expression(*i.right), env)?;
                if is_error(&right) {
                    return Some(right);
                }

                Some(eval_infix_expression(&i.operator, &left, &right))
            }
            Expression::If(if_expr) => Some(eval_if_expression(if_expr, env)),
            Expression::Identifier(i) => Some(eval_identifier(i, &env)),
            Expression::FunctionLiteral(f) => Some(Object::Function(object::Function {
                parameters: f.parameters,
                body: f.body.unwrap(),
                env: Rc::clone(env),
            })),
            Expression::Call(c) => {
                let function = eval(Node::Expression(*c.function), &env).unwrap();
                if is_error(&function) {
                    return Some(function);
                }

                let args = eval_expression(c.arguments, &env);
                if args.len() == 1 && is_error(&args[0]) {
                    return Some(args[0].clone());
                }

                Some(apply_function(function, args))
            }
        },
    }
}

fn eval_program(program: ast::Program, env: &Rc<RefCell<object::Enviroment>>) -> Option<Object> {
    let mut result: Option<Object> = None;

    for statement in program.statements.into_iter() {
        result = eval(Node::Statement(statement), env);
        if let Some(res) = result.clone() {
            match res {
                Object::Return(return_value) => return Some(*return_value.value),
                Object::Error(err) => return Some(Object::Error(err)),
                _ => continue,
            }
        }
    }

    result
}

fn eval_block_statement(
    block: ast::BlockStatement,
    env: &Rc<RefCell<object::Enviroment>>,
) -> Option<Object> {
    let mut result: Option<Object> = None;

    for statement in block.statements.into_iter() {
        result = eval(Node::Statement(statement), env);
        if let Some(res) = result.clone() {
            if matches!(res, Object::Return(_)) || matches!(res, Object::Error(_)) {
                return Some(res);
            }
        }
    }

    result
}

fn eval_identifier(node: ast::Identifier, env: &Rc<RefCell<object::Enviroment>>) -> Object {
    let e = env.borrow();
    let val = e.get(&node.value);
    match val {
        Some(v) => v.clone(),
        None => Object::Error(new_error(format!("identifier not found: {}", node.value))),
    }
}

fn eval_expression(
    exps: Vec<ast::Expression>,
    env: &Rc<RefCell<object::Enviroment>>,
) -> Vec<Object> {
    let mut result = vec![];
    for e in exps.into_iter() {
        let evaluated = eval(Node::Expression(e), env).unwrap();
        if is_error(&evaluated) {
            return vec![evaluated];
        }
        result.push(evaluated);
    }
    result
}

fn apply_function(func: Object, args: Vec<Object>) -> Object {
    if let Object::Function(f) = func {
        let extended_env = extended_function_env(&f, args);
        let evaluated = eval(
            Node::Statement(Statement::Block(f.body)),
            &Rc::new(RefCell::new(extended_env)),
        )
        .unwrap();
        unwrapped_return_value(evaluated)
    } else {
        Object::Error(new_error(format!("not a function: {}", func)))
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
        *return_value.value
    } else {
        obj
    }
}

fn eval_if_expression(ie: ast::IfExpression, env: &Rc<RefCell<object::Enviroment>>) -> Object {
    let condition =
        eval(Node::Expression(*ie.condition), env).unwrap_or(Object::Null(object::Null));

    if is_error(&condition) {
        return condition;
    }

    if is_truthy(condition) {
        eval(Node::Statement(Statement::Block(ie.consequence)), env)
            .unwrap_or(Object::Null(object::Null))
    } else if let Some(alt) = ie.alternative {
        eval(Node::Statement(Statement::Block(alt)), env).unwrap_or(Object::Null(object::Null))
    } else {
        Object::Null(object::Null)
    }
}

fn is_truthy(obj: Object) -> bool {
    match obj {
        Object::Null(_) => false,
        Object::Boolean(object::Boolean { value: true }) => true,
        Object::Boolean(object::Boolean { value: false }) => false,
        _ => true,
    }
}

fn eval_infix_expression(operator: &str, left: &Object, right: &Object) -> Object {
    match (left, right) {
        (Object::Integer(l), Object::Integer(r)) => eval_integer_infix_expression(operator, l, r),
        (Object::Boolean(l), Object::Boolean(r)) => match operator {
            "==" => Object::Boolean(object::Boolean {
                value: l.value == r.value,
            }),
            "!=" => Object::Boolean(object::Boolean {
                value: l.value != r.value,
            }),
            _ => Object::Error(new_error(format!(
                "type mismatch: {left} {operator} {right}"
            ))),
        },
        _ => Object::Error(new_error(format!(
            "type mismatch: {left} {operator} {right}"
        ))),
    }
}

fn eval_prefix_expression(operator: &str, right: Object) -> Object {
    match operator {
        "!" => eval_bang_operator_expression(right),
        "-" => eval_minus_prefix_expression(right),
        _ => Object::Error(new_error(format!("unknown operator: {operator} {right}",))),
    }
}

fn eval_integer_infix_expression(
    operator: &str,
    left: &object::Integer,
    right: &object::Integer,
) -> Object {
    match operator {
        "+" => Object::Integer(object::Integer {
            value: left.value + right.value,
        }),
        "-" => Object::Integer(object::Integer {
            value: left.value - right.value,
        }),
        "*" => Object::Integer(object::Integer {
            value: left.value * right.value,
        }),
        "/" => Object::Integer(object::Integer {
            value: left.value / right.value,
        }),
        "<" => Object::Boolean(object::Boolean {
            value: left.value < right.value,
        }),
        ">" => Object::Boolean(object::Boolean {
            value: left.value > right.value,
        }),
        "==" => Object::Boolean(object::Boolean {
            value: left.value == right.value,
        }),
        "!=" => Object::Boolean(object::Boolean {
            value: left.value != right.value,
        }),
        _ => Object::Error(new_error(format!(
            "unknown operator: {left} {operator} {right}"
        ))),
    }
}

fn eval_minus_prefix_expression(right: Object) -> Object {
    match right {
        Object::Integer(i) => Object::Integer(object::Integer { value: -i.value }),
        _ => Object::Error(new_error(format!("unknown operator: -{right}"))),
    }
}

fn eval_bang_operator_expression(right: Object) -> Object {
    let true_stmt = Object::Boolean(object::Boolean { value: true });
    let false_stmt = Object::Boolean(object::Boolean { value: false });

    match right {
        Object::Boolean(b) => match b.value {
            true => false_stmt,
            false => true_stmt,
        },
        Object::Null(_) => true_stmt,
        _ => false_stmt,
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        evaluation::object::Object,
        lexer::lexer::Lexer,
        parser::{ast::Node, parser::Parser},
    };

    use super::*;

    fn test_eval(input: &str) -> Object {
        let l = Lexer::new(input);
        let mut p = Parser::new(l);
        let program = p.parse_program().expect("Program Is None");
        let env = object::Enviroment::new();

        eval(Node::Program(program), &Rc::new(RefCell::new(env))).expect("Evaluation returned None")
    }

    fn test_integer_object(obj: Object, expected: i64) {
        assert!(matches!(obj, Object::Integer(_)), "Object is not Integer");
        if let Object::Integer(result) = obj {
            assert_eq!(result.value, expected)
        }
    }

    fn test_boolean_object(obj: Object, expected: bool) {
        assert!(matches!(obj, Object::Boolean(_)), "Object is not Integer");
        if let Object::Boolean(result) = obj {
            assert_eq!(result.value, expected)
        }
    }

    fn test_null_object(obj: Object) {
        assert!(
            matches!(obj, Object::Null(object::Null)),
            "object is not NULL."
        )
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
            test_integer_object(evaluated, tt.expected);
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
                expected: Object::Integer(object::Integer { value: 10 }),
            },
            TestCase {
                input: "if (false) { 10 }",
                expected: Object::Null(object::Null),
            },
            TestCase {
                input: "if (1) { 10 }",
                expected: Object::Integer(object::Integer { value: 10 }),
            },
            TestCase {
                input: "if (1 < 2) { 10 }",
                expected: Object::Integer(object::Integer { value: 10 }),
            },
            TestCase {
                input: "if (1 > 2) { 10 }",
                expected: Object::Null(object::Null),
            },
            TestCase {
                input: "if (1 > 2) { 10 } else { 20 }",
                expected: Object::Integer(object::Integer { value: 20 }),
            },
            TestCase {
                input: "if (1 < 2) { 10 } else { 20 }",
                expected: Object::Integer(object::Integer { value: 10 }),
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
                expected: Object::Integer(object::Integer { value: 10 }),
            },
        ];

        for tt in test.iter() {
            let evaluated = test_eval(tt.input);
            match &tt.expected {
                Object::Integer(i) => test_integer_object(evaluated, i.value),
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
            test_integer_object(evaluated, tt.expected);
        }
    }

    #[test]
    fn test_error_handling() {
        struct TestCase<'a> {
            input: &'a str,
            expected: String,
        }

        let test: [TestCase; 8] = [
            TestCase {
                input: "5 + true;",
                expected: "type mismatch: INTEGER + BOOLEAN".to_string(),
            },
            TestCase {
                input: "5 + true; 5;",
                expected: "type mismatch: INTEGER + BOOLEAN".to_string(),
            },
            TestCase {
                input: "-true",
                expected: "unknown operator: -BOOLEAN".to_string(),
            },
            TestCase {
                input: "true + false;",
                expected: "type mismatch: BOOLEAN + BOOLEAN".to_string(),
            },
            TestCase {
                input: "5; true + false; 5",
                expected: "type mismatch: BOOLEAN + BOOLEAN".to_string(),
            },
            TestCase {
                input: "if (10 > 1) { true + false; }",
                expected: "type mismatch: BOOLEAN + BOOLEAN".to_string(),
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
                expected: "type mismatch: BOOLEAN + BOOLEAN".to_string(),
            },
            TestCase {
                input: "foobar",
                expected: "identifier not found: foobar".to_string(),
            },
        ];

        for tt in test.iter() {
            let evaluation = test_eval(tt.input);
            assert!(
                matches!(evaluation, Object::Error(_)),
                "No error object returned."
            );

            if let Object::Error(err) = evaluation {
                assert_eq!(err.message, tt.expected, "Wrong error message.")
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
            test_integer_object(test_eval(tt.input), tt.expected);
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
            test_integer_object(test_eval(tt.input), tt.expected);
        }
    }
}
