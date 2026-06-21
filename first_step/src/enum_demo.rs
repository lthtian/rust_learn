// ABOUTME: Rust枚举和模式匹配演示
// ABOUTME: 演示enum定义、match、if let、Option

/// Rust 的枚举比 C/C++ 强大得多
/// 可以携带数据，是代数数据类型（ADT）

// 基本枚举
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

// 带数据的枚举
enum Message {
    Quit,                       // 无数据
    Move { x: i32, y: i32 },    // 匿名结构体
    Write(String),              // String
    ChangeColor(i32, i32, i32), // 三个 i32
}

// Option 是 Rust 最重要的枚举，替代空指针
// enum Option<T> {
//     Some(T),
//     None,
// }

// Result 用于错误处理
// enum Result<T, E> {
//     Ok(T),
//     Err(E),
// }

impl Message {
    fn process(&self) {
        match self {
            Message::Quit => println!("退出"),
            Message::Move { x, y } => println!("移动到 ({}, {})", x, y),
            Message::Write(text) => println!("写入: {}", text),
            Message::ChangeColor(r, g, b) => println!("颜色: RGB({}, {}, {})", r, g, b),
        }
    }
}

pub fn run() {
    println!("=== 1. 基本枚举 ===");
    let dir = Direction::Up;
    move_player(dir);

    println!("\n=== 2. 带数据的枚举 ===");
    let msgs = [
        Message::Quit,
        Message::Move { x: 10, y: 20 },
        Message::Write(String::from("你好")),
        Message::ChangeColor(255, 0, 0),
    ];
    for msg in &msgs {
        msg.process();
    }

    println!("\n=== 3. match 表达式 ===");
    let number = 7;
    match number {
        1 => println!("一"),
        2 | 3 | 5 | 7 => println!("素数"),
        4..=10 => println!("4到10之间"),
        _ => println!("其他"),
    }

    println!("\n=== 4. match 绑定值 ===");
    let msg = Message::Move { x: 5, y: 10 };
    match msg {
        Message::Move { x, y: 0 } => println!("水平移动到 {}", x),
        Message::Move { x: 0, y } => println!("垂直移动到 {}", y),
        Message::Move { x, y } => println!("移动到 ({}, {})", x, y),
        _ => println!("非移动消息"),
    }

    println!("\n=== 5. Option 处理（替代空指针）===");
    let some_number = Some(42);
    let no_number: Option<i32> = None;

    println!("some_number: {:?}", some_number);
    println!("no_number: {:?}", no_number);

    // 必须处理 None 情况！
    match some_number {
        Some(n) => println!("有值: {}", n),
        None => println!("无值"),
    }

    println!("\n=== 6. if let 简化 ===");
    // 只关心一种情况的简化写法
    let some_value = Some(3);
    if let Some(n) = some_value {
        println!("值是 {}", n);
    }

    // 等价于：
    match some_value {
        Some(n) => println!("值是 {}", n),
        _ => (),
    }

    println!("\n=== 7. while let ===");
    let mut stack = Vec::new();
    stack.push(1);
    stack.push(2);
    stack.push(3);
    while let Some(top) = stack.pop() {
        println!("弹出: {}", top);
    }

    println!("\n=== 8. Option 常用方法 ===");
    let x = Some("value");
    let y: Option<i32> = None;

    // unwrap：获取值，None 会 panic
    // println!("{}", y.unwrap());  // 危险！

    // unwrap_or：提供默认值
    println!("y 的值: {:?}", y.unwrap_or(0));

    // map：转换值
    let doubled = x.map(|s| s.len());
    println!("x 的长度: {:?}", doubled);

    // and_then：链式操作
    let result = Some(5)
        .and_then(|n| Some(n * 2))
        .and_then(|n| if n > 5 { Some(n) } else { None });
    println!("链式结果: {:?}", result);

    println!("\n=== 9. 解构复杂枚举 ===");
    let msg = Message::ChangeColor(0, 160, 255);
    match msg {
        Message::ChangeColor(r, g, b) if r == 0 && g == 0 && b == 0 => {
            println!("黑色");
        }
        Message::ChangeColor(r, g, b) => {
            println!("RGB({}, {}, {})", r, g, b);
        }
        _ => {}
    }
}

fn move_player(dir: Direction) {
    match dir {
        Direction::Up => println!("向上移动"),
        Direction::Down => println!("向下移动"),
        Direction::Left => println!("向左移动"),
        Direction::Right => println!("向右移动"),
    }
}