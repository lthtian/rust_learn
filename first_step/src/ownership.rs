// ABOUTME: Rust所有权系统演示 - 最核心的概念
// ABOUTME: 演示移动、克隆、作用域规则

/// 所有权是Rust最核心的概念
/// 三个规则：
/// 1. 每个值都有一个所有者（owner）
/// 2. 同一时刻只能有一个所有者
/// 3. 所有者离开作用域，值被丢弃

pub fn run() {
    println!("=== 1. 变量作用域 ===");
    {
        let s = "hello";  // s 在此处有效
        println!("{}", s);
    } // s 离开作用域，被丢弃
      // println!("{}", s);  // 错误！s已不存在

    println!("\n=== 2. 移动语义（Move）===");
    let s1 = String::from("hello");  // String 堆分配
    let s2 = s1;  // 所有权转移！s1不再有效
    // println!("{}", s1);  // 错误！s1已被移动
    println!("s2 = {}", s2);  // 正确

    // 对比：基本类型会复制（Copy trait）
    let x = 5;
    let y = x;  // i32 实现了 Copy，所以 x 仍然有效
    println!("x = {}, y = {}", x, y);

    println!("\n=== 3. 克隆（Clone）===");
    let s3 = String::from("hello");
    let s4 = s3.clone();  // 显式深拷贝
    println!("s3 = {}, s4 = {}", s3, s4);  // 两者都有效

    println!("\n=== 4. 函数与所有权 ===");
    let s = String::from("hello");
    takes_ownership(s);  // s 的所有权移入函数
    // println!("{}", s);  // 错误！s已被移动

    let x = 5;
    makes_copy(x);  // i32 是 Copy，x 仍然有效
    println!("x 仍然有效: {}", x);

    println!("\n=== 5. 返回值与所有权 ===");
    let s1 = gives_ownership();  // 函数将所有权移出
    println!("s1 = {}", s1);

    let s2 = String::from("hello");
    let s3 = takes_and_gives_back(s2);  // s2 移入，s3 移出
    println!("s3 = {}", s3);

    println!("\n=== 6. 所有权转移后无法使用原变量 ===");
    let data = vec
![1, 2, 3];
    let data2 = data;  // 移动
    // println!("{:?}", data);
  // 错误！
    println!("data2 = {:?}", data2);
}

fn takes_ownership(some_string: String) {
    println!("收到: {}", some_string);
} // some_string 离开作用域，被丢弃

fn makes_copy(some_integer: i32) {
    println!("收到: {}", some_integer);
} // some_integer 离开作用域，无特殊操作

fn gives_ownership() -> String {
    let some_string = String::from("yours");
    some_string  // 所有权移出给调用者
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string  // 所有权移入又移出
}
