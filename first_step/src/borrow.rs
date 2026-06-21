// ABOUTME: Rust借用和引用演示
// ABOUTME: 演示不可变引用、可变引用、借用规则

/// 借用规则（关键！）：
/// 1. 可以有多个不可变引用
/// 2. 可以有一个可变引用
/// 3. 不可变引用和可变引用不能同时存在
/// 这些规则在编译期检查，防止数据竞争

pub fn run() {
    println!("=== 1. 不可变引用 ===");
    let s1 = String::from("hello");
    let len = calculate_length(&s1);  // 借用，不获取所有权
    println!("'{}' 的长度是 {}", s1, len);  // s1 仍然有效

    println!("\n=== 2. 可变引用 ===");
    let mut s = String::from("hello");
    change(&mut s);  // 可变借用
    println!("修改后: {}", s);  // 输出 "hello, world"

    println!("\n=== 3. 引用作用域 ===");
    let mut s = String::from("hello");
    {
        let r1 = &s;  // 不可变借用
        println!("r1: {}", r1);
    } // r1 离开作用域，可以重新借用
    let r2 = &mut s;  // 现在可以可变借用
    r2.push_str(" world");
    println!("r2: {}", r2);

    println!("\n=== 4. 悬垂引用（Rust不允许）===");
    // let reference = dangle();  // 这行会编译错误
    // Rust 编译器会阻止悬垂引用

    println!("\n=== 5. 多个不可变引用 ===");
    let s = String::from("hello");
    let r1 = &s;
    let r2 = &s;
    println!("r1 = {}, r2 = {}", r1, r2);  // 允许！多个不可变引用

    println!("\n=== 6. 切片引用 ===");
    let s = String::from("hello world");
    let hello = &s[0..5];  // 切片
    let world = &s[6..11];
    println!("hello = {}, world = {}", hello, world);

    // 字符串切片的简写
    let s = String::from("hello");
    let slice = &s[..];  // 完整切片
    println!("完整切片: {}", slice);

    println!("\n=== 7. 数组切片 ===");
    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3];  // [2, 3]
    println!("数组切片: {:?}", slice);

    println!("\n=== 8. 引用规则总结 ===");
    println!("规则1: 可以有多个不可变引用");
    println!("规则2: 可以有一个可变引用");
    println!("规则3: 不可变和可变引用不能同时存在");
    println!("这些规则在编译期检查，保证内存安全！");
}

fn calculate_length(s: &String) -> usize {
    s.len()
} // s 离开作用域，但因为它只是引用，不丢弃数据

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}

// 这个函数会编译错误！Rust阻止悬垂引用
// fn dangle() -> &String {
//     let s = String::from("hello");
//     &s  // 返回局部变量的引用！
// } // s 被丢弃，引用指向无效内存

// 正确做法：返回所有权
fn no_dangle() -> String {
    let s = String::from("hello");
    s  // 所有权移出
}
