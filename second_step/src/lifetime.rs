// ABOUTME: Rust生命周期标注 - &'a T
// ABOUTME: 演示生命周期标注、结构体生命周期、函数生命周期

/// 生命周期标注：告诉编译器引用的有效时间
/// &'a T - 标注生命周期
/// 编译器保证引用不会悬垂

pub fn run() {
    println!("=== 1. 为什么需要生命周期 ===");

    // 编译器需要知道引用是否安全
    // fn longest(x: &str, y: &str) -> &str  // 错误！编译器不知道返回哪个的引用
    fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
        if x.len() > y.len() { x } else { y }
    }

    let string1 = "abcd";
    let string2 = "xyz";
    let result = longest(string1, string2);
    println!("longest: {}", result);

    println!("\n=== 2. 生命周期规则 ===");

    println!("规则1: 每个引用参数有自己的生命周期");
    println!("规则2: 只有一个输入生命周期，赋给输出");
    println!("规则3: 有 &self 或 &mut self，赋给输出");

    println!("\n=== 3. 结构体中的生命周期 ===");

    struct Parser<'a> {
        input: &'a str,  // 结构体持有引用，需要标注生命周期
        pos: usize,
    }

    impl<'a> Parser<'a> {
        fn new(input: &'a str) -> Self {
            Self { input, pos: 0 }
        }

        fn remaining(&self) -> &'a str {
            &self.input[self.pos..]
        }
    }

    let text = "hello world";
    let parser = Parser::new(text);
    println!("remaining: {}", parser.remaining());

    println!("\n=== 4. 生命周期省略 ===");

    // 省略场景：编译器能推断
    fn first_word(s: &str) -> &str {
        let bytes = s.as_bytes();
        for (i, &item) in bytes.iter().enumerate() {
            if item == b' ' {
                return &s[0..i];
            }
        }
        &s[..]
    }

    let s = "hello world";
    println!("first_word: {}", first_word(s));

    println!("\n=== 5. 静态生命周期 ===");

    // &'static - 整个程序运行期间有效
    let static_str: &'static str = "静态字符串";
    println!("static: {}", static_str);

    // 字面量默认是 &'static
    let literal = "literal";
    println!("literal 也是 &'static");

    println!("\n=== 6. 多生命周期参数 ===");

    struct Container<'a, 'b> {
        first: &'a str,
        second: &'b str,
    }

    impl<'a, 'b> Container<'a, 'b> {
        fn first(&self) -> &'a str {
            self.first
        }
        fn second(&self) -> &'b str {
            self.second
        }
    }

    let c = Container {
        first: "hello",
        second: "world",
    };
    println!("Container: {}, {}", c.first(), c.second());

    println!("\n=== 7. 对比 C++ ===");

    println!("C++: 指针有效性靠程序员保证");
    println!("Rust: 编译期强制检查生命周期");
    println!("防止悬垂引用，编译期拒绝危险代码");
}