// ABOUTME: Rust模块系统 - mod + use
// ABOUTME: 演示模块定义、导入、可见性

/// 模块系统：组织代码的核心机制
/// mod - 定义模块
/// use - 导入模块
/// pub - 公开可见

// 定义模块
mod math {
    // 默认私有，pub 才能公开
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn multiply(a: i32, b: i32) -> i32 {
        a * b
    }

    // 私有函数
    fn internal() {
        println!("internal function");
    }

    // 嵌套模块
    pub mod advanced {
        pub fn power(base: i32, exp: u32) -> i32 {
            base.pow(exp)
        }
    }
}

pub fn run() {
    println!("=== 1. 模块基础 ===");

    // 使用完整路径
    println!("add: {}", math::add(1, 2));

    // 使用 use 简化
    use math::multiply;
    println!("multiply: {}", multiply(3, 4));

    println!("\n=== 2. 嵌套模块 ===");

    use math::advanced::power;
    println!("power: {}", power(2, 10));

    println!("\n=== 3. use 别名 ===");

    use math::add as add_numbers;
    println!("alias: {}", add_numbers(5, 6));

    println!("\n=== 4. 批量导入 ===");

    // 导入多个项
    use math::{add, multiply as mul};
    println!("batch: {}, {}", add(1, 1), mul(2, 2));

    println!("\n=== 5. 自我导入 ===");

    // * 导入所有公开项（慎用）
    use math::advanced::*;
    println!("glob: {}", power(3, 3));

    println!("\n=== 6. 可见性规则 ===");

    println!("pub - 公开");
    println!("pub(crate) - crate内可见");
    println!("pub(super) - 父模块可见");
    println!("默认 - 私有");

    println!("\n=== 7. 结构体字段可见性 ===");

    mod shapes {
        pub struct Rectangle {
            pub width: u32,     // 公开
            pub height: u32,    // 公开
            internal_id: u32,   // 私有
        }

        impl Rectangle {
            pub fn new(width: u32, height: u32) -> Self {
                Self {
                    width,
                    height,
                    internal_id: 0,
                }
            }
        }
    }

    let rect = shapes::Rectangle::new(10, 20);
    println!("Rectangle: {}x{}", rect.width, rect.height);
    // rect.internal_id; // 错误！私有字段
}