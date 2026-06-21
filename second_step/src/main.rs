// ABOUTME: Rust进阶学习主入口
// ABOUTME: 属性 + 模块系统 + Cargo + 测试 + 生命周期 + 异步 + 并发 + 宏 + Unsafe

fn main() {
    // ===== 选择要运行的练习 =====

    // 第一部分：元数据与工具链
    attribute::run();    // 属性系统
    module_demo::run();  // 模块系统
    test_demo::run();    // 测试框架

    // 第二部分：核心进阶
    lifetime::run();     // 生命周期标注
    async_demo::run();   // 异步编程
    concurrency::run();  // 并发原语

    // 第三部分：高级特性
    macro_demo::run();   // 宏系统
    unsafe_demo::run();  // Unsafe与FFI
}

// 模块声明
mod attribute;
mod module_demo;
mod test_demo;
mod lifetime;
mod async_demo;
mod concurrency;
mod macro_demo;
mod unsafe_demo;
