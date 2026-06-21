// ABOUTME: Rust属性系统 - #[...] 元数据标注
// ABOUTME: 演示derive、test、cfg、allow等常见属性

/// #[...] 是属性，给编译器的元数据指令
/// #![...] 是内部属性，作用于整个模块/crate

pub fn run() {
    println!("=== 1. #[derive] 自动生成代码 ===");

    #[derive(Debug, Clone, PartialEq)]
    struct Point {
        x: i32,
        y: i32,
    }

    let p1 = Point { x: 1, y: 2 };
    let p2 = p1.clone();
    println!("{:?}", p1);
    println!("p1 == p2: {}", p1 == p2);

    println!("\n=== 2. #[must_use] 必须使用返回值 ===");

    #[must_use = "result must be used"]
    fn compute() -> i32 {
        42
    }
    let result = compute(); // 如果不使用会警告
    println!("result: {}", result);

    println!("\n=== 3. #[allow] 允许特定警告 ===");

    #[allow(unused_variables)]
    let unused_var = 10; // 不会警告未使用

    println!("\n=== 4. #[cfg] 条件编译 ===");

    #[cfg(target_os = "windows")]
    println!("当前是 Windows 系统");

    #[cfg(target_os = "linux")]
    println!("当前是 Linux 系统");

    #[cfg(debug_assertions)]
    println!("Debug 模式");

    println!("\n=== 5. #[inline] 内联优化 ===");

    #[inline]
    fn small_func(x: i32) -> i32 {
        x * 2
    }
    println!("inline result: {}", small_func(5));

    println!("\n=== 6. 内部属性 #![...] ===");

    // 作用于整个模块/crate
    // 通常放在文件顶部
    // #![allow(unused)]
    // #![warn(missing_docs)]

    println!("内部属性作用于整个模块，如 #![allow(unused)]");

    println!("\n=== 7. 常见属性汇总 ===");

    println!("| 属性 | 作用 |");
    println!("|------|------|");
    println!("| #[derive(...)] | 自动实现 trait |");
    println!("| #[test] | 标记测试函数 |");
    println!("| #[cfg(...)] | 条件编译 |");
    println!("| #[allow(...)] | 允许警告 |");
    println!("| #[inline] | 内联优化 |");
    println!("| #[must_use] | 必须使用返回值 |");
    println!("| #[deprecated] | 标记废弃 |");
}