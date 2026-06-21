// ABOUTME: Rust结构体和方法演示
// ABOUTME: 演示结构体定义、方法、关联函数

#[derive(Debug)]  // 自动实现 Debug trait，允许打印
struct User {
    username: String,
    email: String,
    active: bool,
    sign_in_count: u64,
}

// 元组结构体：字段没有名字
struct Color(i32, i32, i32);

// 单元结构体：没有字段
struct AlwaysEqual;

impl User {
    // 关联函数（类似静态方法，没有self）
    fn new(username: String, email: String) -> User {
        User {
            username,
            email,
            active: true,
            sign_in_count: 1,
        }
    }

    // 方法（有self参数）
    fn deactivate(&mut self) {
        self.active = false;
    }

    fn describe(&self) -> String {
        format!(
            "用户 {} ({})，登录 {} 次，状态: {}",
            self.username,
            self.email,
            self.sign_in_count,
            if self.active { "活跃" } else { "未激活" }
        )
    }
}

pub fn run() {
    println!("=== 1. 创建结构体 ===");
    let user1 = User {
        email: String::from("user@example.com"),
        username: String::from("user123"),
        active: true,
        sign_in_count: 1,
    };
    println!("{:?}", user1);

    println!("\n=== 2. 可变结构体 ===");
    let mut user2 = User {
        email: String::from("test@example.com"),
        username: String::from("test"),
        active: true,
        sign_in_count: 1,
    };
    user2.email = String::from("newemail@example.com");
    println!("修改邮箱后: {:?}", user2);

    println!("\n=== 3. 结构体更新语法 ===");
    let user3 = User {
        email: String::from("another@example.com"),
        ..user1  // 其余字段从 user1 复制
    };
    // 注意：user1 的 String 字段已被移动！
    // println!("{:?}", user1);  // 错误！username 已移动
    println!("user3: {:?}", user3);

    println!("\n=== 4. 元组结构体 ===");
    let black = Color(0, 0, 0);
    let white = Color(255, 255, 255);
    println!("黑色: ({}, {}, {})", black.0, black.1, black.2);
    println!("白色: ({}, {}, {})", white.0, white.1, white.2);

    println!("\n=== 5. 关联函数（构造器模式）===");
    let user = User::new(
        String::from("alice"),
        String::from("alice@example.com"),
    );
    println!("创建的用户: {:?}", user);

    println!("\n=== 6. 方法调用 ===");
    let mut user = User::new(
        String::from("bob"),
        String::from("bob@example.com"),
    );
    println!("描述: {}", user.describe());
    user.deactivate();
    println!("停用后: {:?}", user);

    println!("\n=== 7. 方法链 ===");
    let mut user = User::new(
        String::from("charlie"),
        String::from("charlie@example.com"),
    );
    user.deactivate();
    println!("最终状态: {}", user.describe());
}

// 结构体的生命周期标注示例（高级）
// 当结构体包含引用时，需要生命周期标注
// struct ImportantExcerpt<'a> {
//     part: &'a str,
// }