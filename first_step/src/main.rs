// ABOUTME: Rust学习练习主入口
// ABOUTME: 通过修改注释来选择运行哪个练习模块

fn main() {
    // ===== 选择要运行的练习 =====
    // 每次只运行一个，注释掉其他的

    // ownership::run();     // 所有权 - Rust最核心概念
    borrow::run();      // 借用和引用
    struct_demo::run(); // 结构体和方法
    enum_demo::run();   // 枚举和模式匹配
    error::run();       // 错误处理
    trait_demo::run();  // Trait（接口）
    collection::run();  // 集合类型
}

// 模块声明
mod ownership;
mod borrow;
mod struct_demo;
mod enum_demo;
mod error;
mod trait_demo;
mod collection;