// ABOUTME: Rust异步编程 - async/await
// ABOUTME: 演示async函数、Future基础概念

/// 异步编程：非阻塞 I/O
/// async fn - 定义异步函数
/// .await - 等待异步结果
/// 实际项目需要 async 运行时（如 tokio）

pub fn run() {
    println!("=== 1. async 基础概念 ===");

    // async 块返回 Future（状态机）
    let future = async {
        42
    };

    // 阻塞执行演示
    let result = block_on_simple(future);
    println!("async result: {}", result);

    println!("\n=== 2. async 函数 ===");

    async fn fetch_data(id: u32) -> String {
        format!("data_{}", id)
    }

    let data = block_on_simple(fetch_data(1));
    println!("fetched: {}", data);

    println!("\n=== 3. await 链式调用 ===");

    async fn step1() -> u32 { 10 }
    async fn step2(n: u32) -> u32 { n * 2 }
    async fn step3(n: u32) -> String { format!("result: {}", n) }

    let combined = async {
        let a = step1().await;
        let b = step2(a).await;
        step3(b).await
    };

    let result = block_on_simple(combined);
    println!("combined: {}", result);

    println!("\n=== 4. 异步 vs 同步 ===");

    println!("同步：阻塞等待，一个一个执行");
    println!("异步：非阻塞，可并发执行多个 I/O");
    println!("Rust 异步基于状态机，零运行时开销");

    println!("\n=== 5. 实际项目使用 ===");

    println!("Cargo.toml:");
    println!("  tokio = {{ version = \"1\", features = [\"full\"] }}");
    println!();
    println!("代码:");
    println!("  #[tokio::main]");
    println!("  async fn main() {{");
    println!("      let result = async_operation().await;");
    println!("  }}");

    println!("\n=== 6. 常用异步操作 ===");

    println!("网络请求: reqwest::get(url).await?");
    println!("文件读写: tokio::fs::read_to_string(path).await?");
    println!("定时器: tokio::time::sleep(duration).await");
    println!("并发: futures::join!(task1(), task2())");

    println!("\n=== 7. 对比 C++ ===");

    println!("C++20 协程：类似但生态不成熟");
    println!("Rust async：编译期状态机，零开销抽象");
    println!("Go goroutine：有运行时开销，更简单");
    println!("Node.js：单线程事件循环，Rust 多线程更高效");
}

// 简易阻塞执行器（仅供演示）
fn block_on_simple<F: std::future::Future>(future: F) -> F::Output {
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

    fn noop_clone(_: *const ()) -> RawWaker {
        RawWaker::new(std::ptr::null(), &VTABLE)
    }
    fn noop(_: *const ()) {}
    static VTABLE: RawWakerVTable = RawWakerVTable::new(noop_clone, noop, noop, noop);

    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut cx = Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);

    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(output) => return output,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}