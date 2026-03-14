# Rust Unsafe Demo

## 简介

演示 Rust 不安全代码。

## 基本原理

unsafe 块绕过 Rust 的安全检查，用于底层操作。

## 启动和使用

```bash
cargo run
```

## 教程

### 解引用原始指针

```rust
let r = &num as *const i32;
unsafe {
    println!("{}", *r);
}
```

### 调用 unsafe 函数

```rust
unsafe fn dangerous() { }
unsafe { dangerous(); }
```

### FFI 外部函数

```rust
extern "C" {
    fn abs(input: i32) -> i32;
}
unsafe { println!("{}", abs(-5)); }
```

### 可变静态变量

```rust
static mut COUNTER: i32 = 0;
unsafe { COUNTER += 1; }
```
