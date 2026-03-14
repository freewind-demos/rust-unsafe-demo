fn main() {
    println!("=== Rust 不安全代码演示 ===\n");

    // 1. 解引用原始指针
    println!("--- 解引用原始指针 ---");
    let mut num = 5;

    // 创建原始指针（不检查空指针和悬垂指针）
    let r1 = &num as *const i32;
    let r2 = &mut num as *mut i32;

    unsafe {
        println!("原始指针值: {}", *r1);
        *r2 = 10;
        println!("修改后的值: {}", *r2);
    }

    // 2. 调用不安全的函数
    println!("\n--- 调用不安全函数 ---");
    unsafe {
        dangerous_function();
    }

    // 3. FFI 调用外部代码
    println!("\n--- FFI (外部函数接口) ---");
    extern "C" {
        fn abs(input: i32) -> i32;
    }

    unsafe {
        let result = abs(-5);
        println!("abs(-5) = {}", result);
    }

    // 4. 可变静态变量
    println!("\n--- 可变静态变量 ---");
    static mut COUNTER: i32 = 0;

    unsafe {
        COUNTER += 1;
        println!("计数器: {}", COUNTER);
    }

    // 5. 实现不安全的 trait
    println!("\n--- 不安全 trait ---");
    unsafe trait Dangerous {
        fn execute(&self);
    }

    struct MyStruct;
    unsafe impl Dangerous for MyStruct {
        fn execute(&self) {
            println!("执行危险操作");
        }
    }

    let ds = MyStruct;
    unsafe { ds.execute(); }

    // 6. union（联合体）
    println!("\n--- Union ---");
    union MyUnion {
        i: i32,
        f: f32,
    }

    unsafe {
        let u = MyUnion { i: 42 };
        println!("union as i32: {}", u.i);
        println!("union as f32: {}", u.f);
    }

    // 7. 原始类型转换
    println!("\n--- 类型转换 ---");
    let num: i64 = 100;
    let ptr = &num as *const i64 as *const u8;
    unsafe {
        println!("原始指针指向的字节: {}", *ptr);
    }

    println!("\n=== 总结 ===");
    println!("unsafe 块绕过 Rust 的安全检查");
    println!("原始指针解引用需要 unsafe");
    println!("调用外部函数需要 unsafe");
    println!("unsafe 不等于危险，正确使用是安全的");
}

// 不安全函数
unsafe fn dangerous_function() {
    println!("这是一个不安全函数");
}
