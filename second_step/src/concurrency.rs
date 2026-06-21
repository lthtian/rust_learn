// ABOUTME: Rust并发原语 - Arc、Mutex、Channel
// ABOUTME: 演示线程安全、共享状态、消息传递

use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::Duration;

/// 并发原语：线程安全的共享和通信
/// Arc - 原子引用计数（跨线程共享）
/// Mutex - 互斥锁
/// RwLock - 读写锁
/// channel - 消息传递

pub fn run() {
    println!("=== 1. 线程基础 ===");

    let handle = thread::spawn(|| {
        for i in 0..3 {
            println!("spawned thread: {}", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 0..3 {
        println!("main thread: {}", i);
        thread::sleep(Duration::from_millis(1));
    }

    handle.join().unwrap();

    println!("\n=== 2. Arc 跨线程共享 ===");

    // Arc: Atomic Reference Counting
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec
![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Counter: {}", *counter.lock().unwrap());

    println!("\n=== 3. Mutex 互斥锁 ===");

    let data = Mutex::new(5);

    {
        let mut num = data.lock().unwrap();
        *num = 10;
    } // 自动释放锁

    println!("Mutex data: {:?}", data);

    println!("\n=== 4. RwLock 读写锁 ===");

    let lock = RwLock::new(5);

    // 多个读锁可以同时存在
    {
        let r1 = lock.read().unwrap();
        let r2 = lock.read().unwrap();
        println!("read: {} and {}", *r1, *r2);
    } // 释放读锁

    // 写锁独占
    {
        let mut w = lock.write().unwrap();
        *w = 10;
    }

    println!("RwLock data: {:?}", lock);

    println!("\n=== 5. Channel 消息传递 ===");

    let (tx, rx) = std::sync::mpsc::channel();

    thread::spawn(move || {
        let vals = vec
![
            String::from("hi"),
            String::from("from"),
            String::from("the"),
            String::from("thread"),
        ];

        for val in vals {
            tx.send(val).unwrap();
            thread::sleep(Duration::from_millis(100));
        }
    });

    for received in rx {
        println!("Got: {}", received);
    }

    println!("\n=== 6. Send 和 Sync Trait ===");

    println!("Send: 可以在线程间转移所有权");
    println!("Sync: 可以从多个线程安全访问引用");
    println!("Rust 自动判断类型是否 Send/Sync");

    println!("\n=== 7. 对比 C++ ===");

    println!("C++: std::shared_ptr + std::mutex");
    println!("Rust: Arc + Mutex, 编译期检查线程安全");
    println!("Rust 保证不会数据竞争");
}