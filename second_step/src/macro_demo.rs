// ABOUTME: Rust宏系统 - macro_rules! 和过程宏
// ABOUTME: 演示声明宏、重复模式、代码生成

/// 宏：编译期代码生成
/// macro_rules! - 声明宏（类似模板）
/// 过程宏 - 更强大，需要单独 crate

pub fn run() {
    println!("=== 1. 声明宏基础 ===");

    // 简单宏
    macro_rules! say_hello {
        () => {
            println!("Hello!")
        };
    }

    say_hello!();

    println!("\n=== 2. 带参数的宏 ===");

    macro_rules! create_function {
        ($name:ident) => {
            fn $name() {
                println!("Function {:?} called", stringify!($name));
            }
        };
    }

    create_function!(foo);
    create_function!(bar);

    foo();
    bar();

    println!("\n=== 3. 多参数宏 ===");

    macro_rules! add_all {
        ($first:expr, $($rest:expr),+) => {
            $first $(+ $rest)+
        };
    }

    let sum = add_all!(1, 2, 3);
    println!("add_all: {}", sum);

    println!("\n=== 4. 常用宏 ===");

    // vec! 宏的实现
    macro_rules! my_vec {
        ($($x:expr),*) => {
            {
                let mut temp_vec = Vec::new();
                $(temp_vec.push($x);
)*
                temp_vec
            }
        };
    }

    let v = my_vec
![1, 2, 3];
    println!("my_vec: {:?}", v);

    // println! 也是宏
    println!("println 是宏，支持格式化");

    println!("\n=== 5. 片段分类符 ===");

    println!("expr  - 表达式");
    println!("ident - 标识符");
    println!("ty    - 类型");
    println!("stmt  - 语句");
    println!("path  - 路径");
    println!("literal - 字面量");

    println!("\n=== 6. 条件编译宏 ===");

    macro_rules! if_debug {
        ($($code:tt)*) => {
            #[cfg(debug_assertions)]
            { $($code)* }
        };
    }

    if_debug! {
        println!("This only prints in debug mode");
    }

    println!("\n=== 7. 过程宏（概念）===");

    println!("过程宏需要单独的 crate (proc-macro)");
    println!("常见用途：");
    println!("  - #[derive(Custom)] - 自定义 derive");
    println!("  - 属性宏 - #[my_attr]");
    println!("  - 函数宏 - my_macro!(...)");

    println!("\n=== 8. 对比 C++ ===");

    println!("C++ 宏: 预处理器文本替换，无类型检查");
    println!("Rust 宏: 编译期代码生成，有类型检查");
    println!("Rust 宏更安全、更强大");
}