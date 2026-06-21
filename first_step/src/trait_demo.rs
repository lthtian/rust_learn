// ABOUTME: Rust Trait演示
// ABOUTME: 演示trait定义、实现、默认方法、trait bounds

use std::fmt;

/// Trait 类似于其他语言的接口
/// 但更强大：可以有关联类型、默认实现、约束等

// 定义一个 Trait
trait Summary {
    fn summarize(&self) -> String;

    // 默认实现
    fn author(&self) -> String {
        String::from("未知作者")
    }
}

// 另一个 Trait
trait Displayable {
    fn display_info(&self);
}

struct Article {
    title: String,
    content: String,
    author: String,
}

struct Tweet {
    username: String,
    content: String,
}

// 为 Article 实现 Summary trait
impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{} - {}", self.title, self.author)
    }

    fn author(&self) -> String {
        self.author.clone()
    }
}

// 为 Tweet 实现 Summary trait
impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{}: {}", self.username, self.content)
    }
}

// Trait 作为参数
fn print_summary(item: &impl Summary) {
    println!("摘要: {}", item.summarize());
    println!("作者: {}", item.author());
}

// Trait bound 语法（更灵活）
fn print_summary_generic<T: Summary>(item: &T) {
    println!("摘要: {}", item.summarize());
}

// 多个 trait 约束
fn show_all<T: Summary + fmt::Display>(item: &T) {
    println!("显示: {}", item);
    println!("摘要: {}", item.summarize());
}

// where 子句（更清晰）
fn process<T, U>(t: &T, u: &U)
where
    T: Summary,
    U: Summary,
{
    println!("T: {}", t.summarize());
    println!("U: {}", u.summarize());
}

// 返回实现了 trait 的类型
fn create_article() -> impl Summary {
    Article {
        title: String::from("Rust 入门"),
        content: String::from("Rust 是一门安全的系统编程语言"),
        author: String::from("张三"),
    }
}

// 标记 Trait（无方法）
trait Serializable {}

impl Serializable for Article {}

pub fn run() {
    println!("=== 1. 基本 Trait 实现 ===");
    let article = Article {
        title: String::from("Rust 编程"),
        content: String::from("学习 Rust"),
        author: String::from("李四"),
    };
    println!("文章摘要: {}", article.summarize());
    println!("作者: {}", article.author());

    let tweet = Tweet {
        username: String::from("rustdev"),
        content: String::from("今天学了 Trait！"),
    };
    println!("推文摘要: {}", tweet.summarize());

    println!("\n=== 2. Trait 作为参数 ===");
    print_summary(&article);
    print_summary(&tweet);

    println!("\n=== 3. 默认方法 ===");
    println!("推文作者（默认）: {}", tweet.author());
    println!("文章作者（自定义）: {}", article.author());

    println!("\n=== 4. Trait Bound ===");
    print_summary_generic(&article);
    print_summary_generic(&tweet);

    println!("\n=== 5. 多 Trait 约束 ===");
    // show_all 需要 Display + Summary
    // println!("{}", article); // Article 没有实现 Display
    // show_all(&article); // 编译错误

    println!("\n=== 6. where 子句 ===");
    process(&article, &tweet);

    println!("\n=== 7. 返回 impl Trait ===");
    let item = create_article();
    println!("创建的项: {}", item.summarize());

    println!("\n=== 8. 条件实现 ===");
    // 为实现了某个 trait 的类型自动实现另一个 trait
    // 例如：标准库为所有实现了 Display 的类型实现了 ToString

    println!("\n=== 9. 常见标准 Trait ===");

    // Clone：显式复制
    let v1 = vec
![1, 2, 3];
    let v2 = v1.clone();
    println!("克隆: {:?}", v2);

    // Copy：隐式复制（基本类型自动实现）
    let x = 5;
    let y = x;
    println!("Copy: x={}, y={}", x, y);

    // Drop：自定义析构
    struct Droppable {
        name: String,
    }
    impl Drop for Droppable {
        fn drop(&mut self) {
            println!("{} 被销毁", self.name);
        }
    }
    {
        let _d = Droppable { name: String::from("临时对象") };
    } // 离开作用域自动调用 drop

    // From/Into：类型转换
    let s = String::from("hello");
    let s2: String = "world".into();
    println!("From/Into: {} {}", s, s2);

    // Default：默认值
    #[derive(Default)]
    struct Config {
        debug: bool,
        port: u16,
    }
    let config = Config::default();
    println!("默认配置: debug={}, port={}", config.debug, config.port);

    println!("\n=== 10. Trait 对象（动态分发）===");
    // 使用 dyn 关键字实现运行时多态
    let items: Vec<&dyn Summary> = vec
![&article, &tweet];
    for item in items {
        println!("- {}", item.summarize());
    }
}