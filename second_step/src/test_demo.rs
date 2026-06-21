// ABOUTME: Rust测试框架 - #[test] 内置测试
// ABOUTME: 演示单元测试、断言、测试组织

/// Rust 内置测试框架，无需额外依赖
/// #[test] 标记测试函数
/// cargo test 自动运行所有测试

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

pub fn run() {
    println!("=== 测试框架演示 ===");
    println!("运行方式: cargo test");
    println!("测试代码在 #[cfg(test)] 模块中");
}

// 测试模块：只在 cargo test 时编译
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn test_add_positive() {
        let result = add(1, 2);
        assert!(result > 0);
    }

    #[test]
    fn test_divide_success() {
        let result = divide(10.0, 2.0);
        assert_eq!(result, Some(5.0));
    }

    #[test]
    fn test_divide_zero() {
        let result = divide(10.0, 0.0);
        assert_eq!(result, None);
    }

    #[test]
    #[should_panic] // 期望 panic
    fn test_panic() {
        panic!("这个测试应该 panic");
    }

    #[test]
    #[ignore] // 忽略这个测试
    fn test_ignored() {
        println!("这个测试被忽略");
    }

    // 测试组织
    mod nested_tests {
        use super::*;

        #[test]
        fn nested_add() {
            assert_eq!(add(10, 20), 30);
        }
    }
}

// 文档测试：注释中的代码会被测试
/// ```
/// use second_step::test_demo::add;
/// assert_eq!(add(1, 2), 3);
/// ```
pub fn documented_function() {}

// 常用断言总结：
// assert!(expr)         - 表达式为真
// assert_eq!(a, b)      - 相等
// assert_ne!(a, b)      - 不相等
// #[should_panic]       - 期望 panic
// #[ignore]             - 忽略测试
// Result<T, E> 返回值   - 测试失败返回 Err