// ABOUTME: Rust错误处理演示
// ABOUTME: 演示Result、panic、错误传播、自定义错误类型

use std::fs::File;
use std::io::{self, Read};

/// Rust 没有异常！
/// 错误处理方式：
/// 1. panic! - 不可恢复错误（程序终止）
/// 2. Result<T, E> - 可恢复错误（必须处理）

// 自定义错误类型
#[derive(Debug)]
enum MathError {
    DivisionByZero,
    NegativeSquareRoot,
}

// 为自定义错误实现 std::error::Error trait
impl std::fmt::Display for MathError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            MathError::DivisionByZero => write!(f, "除零错误"),
            MathError::NegativeSquareRoot => write!(f, "负数不能开方"),
        }
    }
}

impl std::error::Error for MathError {}

pub fn run() {
    println!("=== 1. panic! 不可恢复错误 ===");
    // panic!("程序崩溃！");
    // 一般用于：数组越界、逻辑错误等

    println!("\n=== 2. Result 处理 ===");
    let result = divide(10.0, 2.0);
    match result {
        Ok(value) => println!("10 / 2 = {}", value),
        Err(e) => println!("错误: {}", e),
    }

    let result = divide(10.0, 0.0);
    match result {
        Ok(value) => println!("10 / 0 = {}", value),
        Err(e) => println!("错误: {}", e),
    }

    println!("\n=== 3. unwrap 和 expect ===");
    // unwrap：成功返回值，失败 panic（快速原型用）
    // expect：自定义 panic 信息
    let ok_result = divide(4.0, 2.0).expect("除法失败");
    println!("4 / 2 = {}", ok_result);

    // let bad_result = divide(4.0, 0.0).unwrap();  // 会 panic！

    println!("\n=== 4. 错误传播（? 运算符）===");
    // ? 运算符：自动返回 Err，简化错误处理
    let result = read_file_content("Cargo.toml");
    match result {
        Ok(content) => println!("文件内容前100字节: {:?}", &content[..100.min(content.len())]),
        Err(e) => println!("读取失败: {}", e),
    }

    println!("\n=== 5. Result 常用方法 ===");
    // ok_or：Option 转 Result
    let opt: Option<i32> = None;
    let res = opt.ok_or("没有值");
    println!("Option 转 Result: {:?}", res);

    // map_err：转换错误类型
    let res = divide(10.0, 0.0)
        .map_err(|e| format!("数学错误: {}", e));
    println!("转换错误: {:?}", res);

    // and_then：链式处理
    let chain_result = divide(10.0, 2.0)
        .and_then(|v| divide(v, 2.0))
        .and_then(|v| divide(v, 2.0));
    println!("链式除法: {:?}", chain_result);

    println!("\n=== 6. or 和 or_else ===");
    let r1: Result<i32, &str> = Ok(10);
    let r2: Result<i32, &str> = Err("错误");

    println!("r1.or(r2) = {:?}", r1.or(r2));
    println!("r2.or(r1) = {:?}", r2.or(r1));

    println!("\n=== 7. unwrap_or 和 unwrap_or_else ===");
    let r: Result<i32, &str> = Err("失败");
    let value = r.unwrap_or(0);
    println!("失败时的默认值: {}", value);

    let value = r.unwrap_or_else(|e| {
        println!("错误: {}", e);
        -1
    });
    println!("动态默认值: {}", value);

    println!("\n=== 8. 自定义错误类型 ===");
    let result = safe_sqrt(4.0);
    println!("sqrt(4) = {:?}", result);

    let result = safe_sqrt(-1.0);
    println!("sqrt(-1) = {:?}", result);
}

fn divide(a: f64, b: f64) -> Result<f64, MathError> {
    if b == 0.0 {
        Err(MathError::DivisionByZero)
    } else {
        Ok(a / b)
    }
}

fn safe_sqrt(x: f64) -> Result<f64, MathError> {
    if x < 0.0 {
        Err(MathError::NegativeSquareRoot)
    } else {
        Ok(x.sqrt())
    }
}

// ? 运算符演示：传播错误
// 函数返回 Result，内部可以用 ?
fn read_file_content(path: &str) -> Result<String, io::Error> {
    let mut file = File::open(path)?;  // 打开失败自动返回 Err
    let mut content = String::new();
    file.read_to_string(&mut content)?;  // 读取失败自动返回 Err
    Ok(content)
}

// try! 宏是 ? 的老版本（已弃用）
// fn old_style() -> Result<String, io::Error> {
//     let mut file = try!(File::open("test.txt"));
//     ...
// }