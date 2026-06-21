// ABOUTME: Rust集合类型演示
// ABOUTME: 演示Vec、String、HashMap及其常用操作

use std::collections::{HashMap, HashSet};

pub fn run() {
    println!("=== 1. Vec 动态数组 ===");

    // 创建
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    // 宏创建
    let v2 = vec
![1, 2, 3, 4, 5];

    // 访问
    let third = &v2[2];
    println!("第三个元素: {}", third);

    // 安全访问（推荐）
    match v2.get(2) {
        Some(value) => println!("安全访问: {}", value),
        None => println!("越界"),
    }

    // 遍历
    print!("遍历: ");
    for i in &v2 {
        print!("{} ", i);
    }
    println!();

    // 可变遍历
    let mut v3 = vec
![1, 2, 3];
    for i in &mut v3 {
        *i *= 2;
    }
    println!("翻倍后: {:?}", v3);

    // 常用方法
    println!("长度: {}", v2.len());
    println!("是否为空: {}", v2.is_empty());
    println!("包含 3: {}", v2.contains(&3));

    // 弹出
    let last = v3.pop();
    println!("弹出: {:?}", last);
    println!("剩余: {:?}", v3);

    // 迭代器方法
    let sum: i32 = v2.iter().sum();
    let doubled: Vec<i32> = v2.iter().map(|x| x * 2).collect();
    let evens: Vec<&i32> = v2.iter().filter(|x| *x % 2 == 0).collect();
    println!("总和: {}", sum);
    println!("翻倍: {:?}", doubled);
    println!("偶数: {:?}", evens);

    println!("\n=== 2. String 字符串 ===");

    // 创建
    let mut s = String::new();
    s.push_str("hello");
    s.push('!');
    println!("push 后: {}", s);

    // from
    let s2 = String::from("你好世界");
    println!("from: {}", s2);

    // 字符串切片
    let hello = &s[0..5];
    println!("切片: {}", hello);

    // 遍历
    print!("字符: ");
    for c in s.chars() {
        print!("{} ", c);
    }
    println!();

    print!("字节: ");
    for b in s.bytes() {
        print!("{} ", b);
    }
    println!();

    // 拼接
    let s3 = String::from("Hello, ");
    let s4 = String::from("world!");
    let s5 = s3 + &s4;  // s3 被移动，s4 被借用
    println!("拼接: {}", s5);

    // format!（推荐）
    let s6 = format!("{}-{}-{}", 2024, 1, 15);
    println!("format: {}", s6);

    // 替换
    let s7 = "I like Rust".replace("like", "love");
    println!("替换: {}", s7);

    // 分割
    let parts: Vec<&str> = "a,b,c".split(',').collect();
    println!("分割: {:?}", parts);

    // 修剪
    let trimmed = "  hello  ".trim();
    println!("修剪: '{}'", trimmed);

    println!("\n=== 3. HashMap 哈希表 ===");

    // 创建
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Red"), 50);

    // 从 Vec 创建
    let teams = vec
![String::from("Blue"), String::from("Red")];
    let initial_scores = vec
![10, 50];
    let team_scores: HashMap<_, _> = teams.into_iter().zip(initial_scores.into_iter()).collect();
    println!("team_scores: {:?}", team_scores);

    // 访问
    let team_name = String::from("Blue");
    let score = scores.get(&team_name);
    println!("Blue 分数: {:?}", score);

    // 遍历
    for (key, value) in &scores {
        println!("{}: {}", key, value);
    }

    // 更新
    scores.insert(String::from("Blue"), 25);  // 覆盖
    println!("更新后: {:?}", scores);

    // 只在键不存在时插入
    scores.entry(String::from("Yellow")).or_insert(50);
    scores.entry(String::from("Blue")).or_insert(100);  // 不会插入
    println!("entry 后: {:?}", scores);

    // 根据旧值更新
    let text = "hello world wonderful world";
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }
    println!("词频: {:?}", map);

    println!("\n=== 4. HashSet 哈希集合 ===");
    let mut set: HashSet<i32> = HashSet::new();
    set.insert(1);
    set.insert(2);
    set.insert(3);

    println!("集合: {:?}", set);
    println!("包含 2: {}", set.contains(&2));

    // 去重
    let nums = vec
![1, 1, 2, 2, 3, 3, 4];
    let unique: HashSet<i32> = nums.into_iter().collect();
    println!("去重: {:?}", unique);

    // 集合操作
    let a: HashSet<i32> = vec
![1, 2, 3].into_iter().collect();
    let b: HashSet<i32> = vec
![2, 3, 4].into_iter().collect();
    println!("交集: {:?}", a.intersection(&b).collect::<Vec<_>>());
    println!("并集: {:?}", a.union(&b).collect::<Vec<_>>());
    println!("差集: {:?}", a.difference(&b).collect::<Vec<_>>());

    println!("\n=== 5. 迭代器进阶 ===");
    let v = vec
![1, 2, 3, 4, 5];

    // 链式调用
    let result: Vec<i32> = v.iter()
        .filter(|x| *x % 2 == 0)  // 过滤偶数
        .map(|x| x * 3)            // 乘以 3
        .take(2)                    // 取前 2 个
        .collect();
    println!("链式处理: {:?}", result);

    // fold（归约）
    let sum = (1..=10).fold(0, |acc, x| acc + x);
    println!("1-10 求和: {}", sum);

    // enumerate
    for (i, v) in vec
!['a', 'b', 'c'].iter().enumerate() {
        println!("索引 {}: {}", i, v);
    }

    // zip
    let names = vec
!["Alice", "Bob"];
    let ages = vec
![25, 30];
    let pairs: Vec<_> = names.iter().zip(ages.iter()).collect();
    println!("配对: {:?}", pairs);
}