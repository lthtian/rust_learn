// ABOUTME: Rust Unsafe 与 FFI - 绕过编译器检查
// ABOUTME: 演示裸指针、调用C代码、安全抽象

/// unsafe: 绕过编译器安全检查
/// 用于：
/// 1. 裸指针操作
/// 2. 调用 C 代码 (FFI)
/// 3. 性能关键路径
/// 4. 实现安全抽象

pub fn run() {
    println!("=== 1. unsafe 块 ===");

    // unsafe 块中可以：
    // - 解引用裸指针
    // - 调用 unsafe 函数
    // - 访问可变静态变量
    // - 实现 unsafe trait

    let mut num = 5;

    // 创建裸指针（创建本身是安全的）
    let r1 = &num as *const i32;
    let r2 = &mut num as *mut i32;

    // 解引用裸指针（需要 unsafe）
    unsafe {
        println!("r1: {}", *r1);
        *r2 = 10;
        println!("r2: {}", *r2);
    }

    println!("\n=== 2. unsafe 函数 ===");

    unsafe fn dangerous() -> i32 {
        42
    }

    unsafe {
        let result = dangerous();
        println!("dangerous: {}", result);
    }

    println!("\n=== 3. 可变静态变量 ===");

    static mut COUNTER: u32 = 0;

    unsafe {
        COUNTER += 1;
        println!("COUNTER: {}", COUNTER);
    }

    println!("\n=== 4. FFI 调用 C 函数 ===");

    // 声明外部 C 函数
    extern "C" {
        // 标准库函数示例（实际需要链接）
        // fn abs(input: i32) -> i32;
    }

    // 使用 Rust 标准库的 C 兼容函数
    let abs_value = i32::abs(-10);
    println!("abs(-10): {}", abs_value);

    println!("\n=== 5. 安全抽象 ===");

    // 将 unsafe 封装成安全 API
    fn safe_split_at(slice: &[i32], mid: usize) -> (&[i32], &[i32]) {
        // 内部使用 unsafe，但对外是安全的
        if mid > slice.len() {
            panic!("mid out of bounds");
        }
        unsafe {
            (
                std::slice::from_raw_parts(slice.as_ptr(), mid),
                std::slice::from_raw_parts(slice.as_ptr().add(mid), slice.len() - mid),
            )
        }
    }

    let arr = [1, 2, 3, 4, 5];
    let (left, right) = safe_split_at(&arr, 2);
    println!("split: {:?}, {:?}", left, right);

    println!("\n=== 6. unsafe 的责任 ===");

    println!("使用 unsafe 时，程序员必须保证：");
    println!("1. 内存安全");
    println!("2. 不会数据竞争");
    println!("3. 不会悬垂指针");
    println!("4. 正确处理未初始化内存");

    println!("\n=== 7. 何时使用 unsafe ===");

    println!("场景1: 调用 C 库");
    println!("场景2: 性能关键路径");
    println!("场景3: 实现底层抽象");
    println!("场景4: 与硬件交互");

    println!("\n=== 8. 对比 C++ ===");

    println!("C++: 所有指针操作都是 unsafe");
    println!("Rust: unsafe 显式标记，隔离危险代码");
    println!("Rust 默认安全，unsafe 是例外");
}