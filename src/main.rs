#![no_std]      // 不要标准库
#![no_main]

use zfi::{println, pause, Status, main as zfi_main};

#[zfi_main]     // 帮你生成入口、panic 处理、分配器
fn main() -> Status {
    println!("Hello World from Rust UEFI!");
    pause();    // 等人按任意键，方便拍照
    Status::SUCCESS
}
